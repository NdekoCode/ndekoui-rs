pub mod board_filters;
pub mod board_lane;
pub mod board_moves;
pub mod card_parts;
pub mod data;
pub mod drag_overlay_card;
pub mod filter_menu;
pub mod filter_pill;
pub mod hidden_columns;

use std::collections::{HashMap, HashSet};

use ndekoui_gpui::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, sortable_keyboard_coordinates,
};
use ndekoui_gpui::icons::{EllipsisIcon, EyeOffIcon, PlusIcon};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, ValueVelocity,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};

use crate::components::lib::motion_presets::SPRING;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use self::board_filters::{Filters, active_filter_count_of, matches_filters};
use self::board_lane::BoardLane;
use self::board_moves::{
    detect_board_collision, hidden_lane_of, lane_of, move_across_lanes, move_to_lane_end,
    reorder_in_lane, target_lane_of,
};
use self::data::{
    Columns, IssueType, LANES, LaneId, Priority, TASK_PREFIX, TEAM_NAME, Task, first_columns,
    first_tasks,
};
use self::drag_overlay_card::OverlayCard;
use self::filter_menu::FilterMenu;
use self::filter_pill::FilterPill;
use self::hidden_columns::HiddenColumns;

const DROP_ANIMATION: DropAnimation = DropAnimation {
    duration_ms: 220,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
    active_opacity: "0.4",
};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: Some(sortable_keyboard_coordinates),
};

const SCREEN_READER_INSTRUCTIONS: &str = "To pick up a task, press Space or Enter. Use the arrow keys to move it between lanes and cards, Space or Enter to drop it, Escape to cancel.";

const LANE_EXIT: Transition = Transition::tween(0.12, EASE_IN_OUT);

const LANE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: LANE_EXIT,
    delay: 0.0,
    exit_transition: LANE_EXIT,
    exit_delay: 0.0,
};

const INITIAL_HIDDEN_LANES: [LaneId; 1] = [LaneId::Backlog];

const NO_MATCH_LINE: &str = "No task here matches the filters";

const DROP_LINE: &str = "Drop a task here or create one";

const HIDDEN_COLUMNS_KEY: &str = "hidden-columns";

#[derive(Clone, Copy, PartialEq)]
enum Entry {
    Lane(LaneId),
    HiddenColumns,
}

#[derive(Clone, Copy, PartialEq)]
struct BoardCounts {
    all: usize,
    board: usize,
    matching: usize,
    has_filters: bool,
}

fn initial_filters() -> Filters {
    Filters {
        priorities: vec![Priority::Urgent, Priority::High],
        assignee_ids: Vec::new(),
        labels: Vec::new(),
    }
}

fn drop_animation_of(should_reduce_motion: bool) -> Option<DropAnimation> {
    if should_reduce_motion {
        return None;
    }
    Some(DROP_ANIMATION)
}

fn lane_label_of(lane: Option<LaneId>) -> &'static str {
    let Some(lane) = lane else {
        return "the board";
    };
    lane.meta().label
}

fn number_value_of(number: &str) -> u32 {
    let digits = number.chars().filter(char::is_ascii_digit);
    let digits: String = digits.collect();
    digits.parse().unwrap_or(0)
}

fn highest_number_of(tasks: &HashMap<String, Task>) -> u32 {
    let numbers = tasks.values().map(|task| number_value_of(&task.number));
    numbers.max().unwrap_or(0)
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn number_of(tasks: &HashMap<String, Task>, task_id: &str) -> String {
    tasks[task_id].number.clone()
}

fn visible_lanes_of(hidden_lane_ids: &[LaneId]) -> Vec<LaneId> {
    let lanes = LANES.iter().map(|lane| lane.id);
    let visible = lanes.filter(|lane| !hidden_lane_ids.contains(lane));
    visible.collect()
}

fn hidden_lanes_of(hidden_lane_ids: &[LaneId]) -> Vec<LaneId> {
    let lanes = LANES.iter().map(|lane| lane.id);
    let hidden = lanes.filter(|lane| hidden_lane_ids.contains(lane));
    hidden.collect()
}

fn entries_of(hidden_lane_ids: &[LaneId]) -> Vec<Entry> {
    let visible_lanes = visible_lanes_of(hidden_lane_ids);
    let lanes = visible_lanes.into_iter();
    let mut entries: Vec<Entry> = lanes.map(Entry::Lane).collect();
    let has_hidden_lanes = !hidden_lane_ids.is_empty();
    if has_hidden_lanes {
        entries.push(Entry::HiddenColumns);
    }
    entries
}

fn entry_key_of(entry: &Entry) -> &'static str {
    match entry {
        Entry::Lane(lane) => lane.value(),
        Entry::HiddenColumns => HIDDEN_COLUMNS_KEY,
    }
}

fn all_tasks_of(columns: &Columns, tasks: &HashMap<String, Task>) -> Vec<Task> {
    let task_ids = columns.iter().flatten();
    let all = task_ids.map(|task_id| tasks[task_id].clone());
    all.collect()
}

fn is_task_matching(tasks: &HashMap<String, Task>, filters: &Filters, task_id: &str) -> bool {
    let task = &tasks[task_id];
    matches_filters(task, filters)
}

fn filtered_ids_of(
    task_ids: &[String],
    tasks: &HashMap<String, Task>,
    filters: &Filters,
) -> Vec<String> {
    let matching = task_ids
        .iter()
        .filter(|task_id| is_task_matching(tasks, filters, task_id));
    matching.cloned().collect()
}

fn board_counts_of(
    columns: &Columns,
    tasks: &HashMap<String, Task>,
    filters: &Filters,
    hidden_lane_ids: &[LaneId],
) -> BoardCounts {
    let lanes = columns.iter();
    let all: usize = lanes.map(Vec::len).sum();
    let mut board = 0;
    let mut matching = 0;
    for lane in visible_lanes_of(hidden_lane_ids) {
        let task_ids = &columns[lane as usize];
        let matching_ids = filtered_ids_of(task_ids, tasks, filters);
        board += task_ids.len();
        matching += matching_ids.len();
    }
    let active_count = active_filter_count_of(filters);
    BoardCounts {
        all,
        board,
        matching,
        has_filters: active_count > 0,
    }
}

fn hidden_by_filters_of(counts: BoardCounts) -> usize {
    if !counts.has_filters {
        return 0;
    }
    counts.board - counts.matching
}

fn meta_text_of(counts: BoardCounts) -> String {
    let task_count_text = count_label(counts.all, "task", "tasks");
    if !counts.has_filters {
        return task_count_text;
    }
    format!("{task_count_text} · {} shown", counts.matching)
}

fn empty_line_of(columns: &Columns, lane: LaneId) -> &'static str {
    let has_tasks = !columns[lane as usize].is_empty();
    if has_tasks {
        return NO_MATCH_LINE;
    }
    DROP_LINE
}

fn over_lane_of(columns: &Columns, over_id: &str) -> Option<LaneId> {
    let hidden_lane = hidden_lane_of(over_id);
    if hidden_lane.is_some() {
        return hidden_lane;
    }
    target_lane_of(columns, over_id)
}

fn dropped_lane_of(columns: &Columns, event: &DragEvent) -> Option<LaneId> {
    let Some(over) = &event.over else {
        return lane_of(columns, &event.active);
    };
    over_lane_of(columns, &over.id)
}

fn draft_task_of(task_number: u32, title: String, filters: &Filters) -> Task {
    let first_priority = filters.priorities.first();
    let priority = first_priority.copied().unwrap_or(Priority::Medium);
    let first_assignees = filters.assignee_ids.iter().take(1);
    let assignee_ids = first_assignees.copied().collect();
    let first_labels = filters.labels.iter().take(1);
    let labels = first_labels.copied().collect();
    Task {
        id: format!("task-{task_number}"),
        number: format!("{TASK_PREFIX}-{task_number}"),
        title,
        issue_type: IssueType::Task,
        priority,
        size: None,
        labels,
        assignee_ids,
        estimate_minutes: 0,
        worked_minutes: 0,
        is_tracked: false,
    }
}

fn default_composer_lane_of(hidden_lane_ids: &[LaneId]) -> Option<LaneId> {
    let visible_lanes = visible_lanes_of(hidden_lane_ids);
    let has_todo = visible_lanes.contains(&LaneId::Todo);
    if has_todo {
        return Some(LaneId::Todo);
    }
    visible_lanes.first().copied()
}

fn entry_look_of(entry: Entry) -> Look {
    match entry {
        Entry::Lane(_) => Look::new().flex().max_h_full(),
        Entry::HiddenColumns => Look::new().flex(),
    }
}

fn layout_of(entries: &[Entry]) -> String {
    let keys = entries.iter().map(entry_key_of);
    let keys: Vec<&str> = keys.collect();
    keys.join("\n")
}

async fn settle_moved_lane(moved_lane: CopyValue<bool>) {
    let mut frames = Frames::start();
    frames.next().await;
    moved_lane.set(false);
}

struct LaneMenu {
    key: Key,
    lane: LaneId,
    on_hide: EventHandler<LaneId>,
}

component!(LaneMenu);

impl LaneMenu {
    #[track_caller]
    pub fn new(lane: LaneId) -> Self {
        Self {
            key: Key::here(),
            lane,
            on_hide: Callback::new(|_| {}),
        }
    }

    pub fn on_hide(mut self, on_hide: impl Fn(LaneId) + 'static) -> Self {
        self.on_hide = Callback::new(on_hide);
        self
    }
}

impl RenderOnce for LaneMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lane, on_hide, .. } = self;

        let meta = lane.meta();
        let trigger_label = format!("Actions for the {} column", meta.label);
        let ghost_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([ghost_look, Look::new().text_color(theme().muted_foreground)]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label(trigger_label)
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(11.0)))
                    .align(Align::End)
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| on_hide.call(lane))
                            .child(EyeOffIcon::new())
                            .child("Hide column"),
                    ),
            )
    }
}

struct BoardEntry {
    key: Key,
    presence: PresenceRow,
    look: Look,
    children: Vec<AnyElement>,
}

component!(BoardEntry);

impl BoardEntry {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for BoardEntry {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BoardEntry {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            look,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, LANE_PRESENCE);
        let own_look = presence.look();
        let has_look = !own_look.is_empty();
        let style = has_look.then(|| own_look);
        div()
            .look(cn([look, style.unwrap_or_default()]))
            .children(children)
            .carried(presence)
    }
}

pub struct Boards02 {
    key: Key,
}

component!(Boards02);
ndekoui_gpui::default_new!(Boards02);

#[allow(dead_code)]
impl Boards02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Boards02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let columns = use_signal(window, cx, first_columns);
        let tasks = use_signal(window, cx, first_tasks);
        let filters = use_signal(window, cx, initial_filters);
        let hidden_lane_ids = use_signal(window, cx, || INITIAL_HIDDEN_LANES.to_vec());
        let target_lane_id = use_signal(window, cx, || None::<LaneId>);
        let composer_lane_id = use_signal(window, cx, || None::<LaneId>);
        let new_task_ids = use_signal(window, cx, HashSet::<String>::new);
        let snapshot = use_hook(window, cx, || CopyValue::new(None::<Columns>));
        let last_over_id = use_hook(window, cx, || CopyValue::new(None::<String>));
        let moved_lane = use_hook(window, cx, || CopyValue::new(false));
        let next_number = use_hook(window, cx, || {
            let highest = highest_number_of(&tasks.peek());
            CopyValue::new(highest + 1)
        });
        let drag_x = use_hook(window, cx, || {
            CopyValue::new(ValueVelocity::new(0.0, now_ms()))
        });
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let dnd_context_id = use_id(window, cx);
        let slide = use_layout_slide(window, cx);

        let counts = board_counts_of(
            &columns.read(),
            &tasks.read(),
            &filters.read(),
            &hidden_lane_ids.read(),
        );
        let meta_text = meta_text_of(counts);
        let hidden_by_filters = hidden_by_filters_of(counts);
        let all_tasks = all_tasks_of(&columns.read(), &tasks.read());
        let hidden_lanes = hidden_lanes_of(&hidden_lane_ids.read());
        let entries = entries_of(&hidden_lane_ids.read());
        let layout = layout_of(&entries);
        slide.follow(&layout, &SPRING, should_reduce_motion());
        let list = use_presence_list(window, cx, &entries, entry_key_of, PresenceMode::PopLayout);
        let rows = list.rows();

        let collision = use_callback(window, cx, {
            let columns = columns.clone();
            let moved_lane = moved_lane.clone();
            move |args: CollisionArgs| {
                let hits = detect_board_collision(&args, &columns.peek());
                if let Some(first) = hits.first() {
                    last_over_id.set(Some(first.id.clone()));
                    return hits;
                }
                if moved_lane.cloned() {
                    last_over_id.set(Some(args.active.clone()));
                }
                let Some(id) = last_over_id.cloned() else {
                    return Vec::new();
                };
                vec![Collision { id, value: 0.0 }]
            }
        });

        let on_drag_start_spoken = use_callback(window, cx, {
            let columns = columns.clone();
            let tasks = tasks.clone();
            move |event: DragEvent| {
                let lane = lane_of(&columns.peek(), &event.active);
                let number = number_of(&tasks.peek(), &event.active);
                let lane_label = lane_label_of(lane);
                format!("Picked up {number} in {lane_label}")
            }
        });
        let on_drag_over_spoken = use_callback(window, cx, {
            let columns = columns.clone();
            let tasks = tasks.clone();
            move |event: DragEvent| {
                let number = number_of(&tasks.peek(), &event.active);
                let Some(over) = event.over else {
                    return format!("{number} is no longer over a lane");
                };
                let lane = over_lane_of(&columns.peek(), &over.id);
                let lane_label = lane_label_of(lane);
                format!("{number} is over {lane_label}")
            }
        });
        let on_drag_end_spoken = use_callback(window, cx, {
            let columns = columns.clone();
            let tasks = tasks.clone();
            move |event: DragEvent| {
                let lane = dropped_lane_of(&columns.peek(), &event);
                let number = number_of(&tasks.peek(), &event.active);
                let lane_label = lane_label_of(lane);
                format!("{number} dropped in {lane_label}")
            }
        });
        let on_drag_cancel_spoken = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |event: DragEvent| {
                let number = number_of(&tasks.peek(), &event.active);
                format!("Moving {number} was cancelled")
            }
        });
        let announcements = Announcements {
            on_drag_start: on_drag_start_spoken,
            on_drag_over: on_drag_over_spoken,
            on_drag_end: on_drag_end_spoken,
            on_drag_cancel: on_drag_cancel_spoken,
        };

        let handle_drag_start = {
            let columns = columns.clone();
            let composer_lane_id = composer_lane_id.clone();
            let drag_x = drag_x.clone();
            let snapshot = snapshot.clone();
            let target_lane_id = target_lane_id.clone();
            move |event: DragEvent| {
                let current = columns.cloned();
                let lane = lane_of(&current, &event.active);
                snapshot.set(Some(current));
                let now = now_ms();
                drag_x.with_mut(|drag_x| drag_x.set(0.0, now));
                target_lane_id.set(lane);
                composer_lane_id.set(None);
            }
        };

        let handle_drag_move = {
            let drag_x = drag_x.clone();
            move |event: DragEvent| {
                let now = now_ms();
                drag_x.with_mut(|drag_x| drag_x.set(event.delta.x, now));
            }
        };

        let handle_drag_over = {
            let columns = columns.clone();
            let target_lane_id = target_lane_id.clone();
            move |event: DragEvent| {
                let Some(over) = &event.over else {
                    return;
                };
                let hidden_lane = hidden_lane_of(&over.id);
                if hidden_lane.is_some() {
                    target_lane_id.set(hidden_lane);
                    return;
                }
                let current = columns.cloned();
                let over_lane = target_lane_of(&current, &over.id);
                target_lane_id.set(over_lane);
                let from_lane = lane_of(&current, &event.active);
                let is_other_lane = from_lane != over_lane;
                if !is_other_lane {
                    return;
                }
                moved_lane.set(true);
                let next = move_across_lanes(&current, &event, over);
                columns.set(next);
                spawn(settle_moved_lane(moved_lane));
            }
        };

        let handle_drag_end = {
            let columns = columns.clone();
            let snapshot = snapshot.clone();
            let target_lane_id = target_lane_id.clone();
            move |event: DragEvent| {
                target_lane_id.set(None);
                snapshot.set(None);
                let Some(over) = &event.over else {
                    return;
                };
                let current = columns.cloned();
                let hidden_lane = hidden_lane_of(&over.id);
                if let Some(hidden_lane) = hidden_lane {
                    let next = move_to_lane_end(&current, &event.active, hidden_lane);
                    columns.set(next);
                    return;
                }
                let next = reorder_in_lane(&current, &event.active, &over.id);
                columns.set(next);
            }
        };

        let handle_drag_cancel = {
            let columns = columns.clone();
            let target_lane_id = target_lane_id.clone();
            move |_: DragEvent| {
                let saved = snapshot.cloned();
                if let Some(saved) = saved {
                    columns.set(saved);
                }
                snapshot.set(None);
                target_lane_id.set(None);
            }
        };

        let open_composer = use_callback(window, cx, {
            let composer_lane_id = composer_lane_id.clone();
            move |lane: LaneId| composer_lane_id.set(Some(lane))
        });
        let close_composer = use_callback(window, cx, {
            let composer_lane_id = composer_lane_id.clone();
            move |_: ()| composer_lane_id.set(None)
        });
        let create_task = use_callback(window, cx, {
            let columns = columns.clone();
            let filters = filters.clone();
            let new_task_ids = new_task_ids.clone();
            let tasks = tasks.clone();
            move |(lane, title): (LaneId, String)| {
                let task_number = next_number.cloned();
                next_number.set(task_number + 1);
                let task = draft_task_of(task_number, title, &filters.peek());
                let task_id = task.id.clone();
                tasks.write().insert(task_id.clone(), task);
                new_task_ids.write().insert(task_id.clone());
                columns.write()[lane as usize].push(task_id);
            }
        });
        let hide_lane = use_callback(window, cx, {
            let composer_lane_id = composer_lane_id.clone();
            let hidden_lane_ids = hidden_lane_ids.clone();
            move |lane: LaneId| {
                hidden_lane_ids.write().push(lane);
                composer_lane_id.set(None);
            }
        });
        let show_lane = use_callback(window, cx, {
            let hidden_lane_ids = hidden_lane_ids.clone();
            move |lane: LaneId| {
                hidden_lane_ids.write().retain(|id| *id != lane);
            }
        });
        let change_filters = use_callback(window, cx, {
            let filters = filters.clone();
            move |next: Filters| filters.set(next)
        });
        let clear_filters = use_callback(window, cx, {
            let filters = filters.clone();
            move |_: ()| filters.set(Filters::default())
        });

        let entry_view = {
            let composer_lane_id = composer_lane_id.clone();
            let filters = filters.clone();
            let tasks = tasks.clone();
            move |entry: Entry| -> AnyElement {
                let Entry::Lane(lane) = entry else {
                    return HiddenColumns::new(hidden_lanes.clone(), columns())
                        .when_some(target_lane_id(), |parent, target_lane_id| {
                            parent.target_lane_id(target_lane_id)
                        })
                        .on_show({
                            let show_lane = show_lane.clone();
                            move |event| show_lane.call(event)
                        })
                        .into_any_element();
                };
                let all_columns = columns.read();
                let lane_task_ids = &all_columns[lane as usize];
                let task_ids = filtered_ids_of(lane_task_ids, &tasks.read(), &filters.read());
                let empty_line = empty_line_of(&all_columns, lane);
                BoardLane::new(lane, task_ids, tasks, new_task_ids)
                    .is_target(target_lane_id() == Some(lane))
                    .is_composer_open(composer_lane_id() == Some(lane))
                    .empty_line(empty_line)
                    .menu(
                        LaneMenu::new(lane)
                            .on_hide({
                                let hide_lane = hide_lane.clone();
                                move |event| hide_lane.call(event)
                            })
                            .into_any_element(),
                    )
                    .on_open_composer({
                        let open_composer = open_composer.clone();
                        move |event| open_composer.call(event)
                    })
                    .on_close_composer({
                        let close_composer = close_composer.clone();
                        move |event| close_composer.call(event)
                    })
                    .on_create_task({
                        let create_task = create_task.clone();
                        move |event| create_task.call(event)
                    })
                    .into_any_element()
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h_0()
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_shrink_0()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_4()
                            .py_3()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(format!("{TEAM_NAME} board")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(meta_text),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_2())
                            .child(
                                FilterMenu::new(all_tasks, filters())
                                    .on_change(move |event| change_filters.call(event)),
                            )
                            .child(
                                Button::new()
                                    .on_click(move |_| {
                                        let lane =
                                            default_composer_lane_of(&hidden_lane_ids.peek());
                                        if lane.is_some() {
                                            composer_lane_id.set(lane);
                                        }
                                    })
                                    .child(PlusIcon::new())
                                    .child("Create task"),
                            ),
                    ),
            )
            .child(
                DndContext::new()
                    .id(dnd_context_id)
                    .sensors(SENSORS)
                    .collision(move |event| collision.call(event))
                    .announcements(announcements)
                    .instructions(SCREEN_READER_INSTRUCTIONS)
                    .on_drag_start(handle_drag_start)
                    .on_drag_move(handle_drag_move)
                    .on_drag_over(handle_drag_over)
                    .on_drag_end(handle_drag_end)
                    .on_drag_cancel(handle_drag_cancel)
                    .child(
                        div()
                            .look(Look::new().relative().flex().min_h_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(Look::new().min_h_0().flex_1().overflow_x_scroll())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .h_full()
                                                    .w_fit()
                                                    .items_start()
                                                    .gap_3()
                                                    .px_4()
                                                    .py_3()
                                                    .md(|look| look.px_6()),
                                            )
                                            .children(rows.into_iter().map(|row| {
                                                BoardEntry::new(row.presence)
                                                    .key(row.key)
                                                    .look(entry_look_of(row.item))
                                                    .child(entry_view(row.item))
                                            })),
                                    ),
                            )
                            .child(
                                FilterPill::new()
                                    .hidden_count(hidden_by_filters)
                                    .on_clear(move |event| clear_filters.call(event)),
                            ),
                    )
                    .child(
                        DragOverlay::new()
                            .drop_animation(drop_animation_of(should_reduce_motion()))
                            .render(move |id: String| {
                                let task = tasks.read()[&id].clone();
                                OverlayCard::new(task, drag_x).into_any_element()
                            }),
                    ),
            )
    }
}
