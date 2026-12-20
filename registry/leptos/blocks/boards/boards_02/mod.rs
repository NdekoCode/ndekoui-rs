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

use leptos::attr::custom::custom_attribute;
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, sortable_keyboard_coordinates,
};
use ndekoui_leptos::icons::{EllipsisIcon, EyeOffIcon, PlusIcon};
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, ValueVelocity,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

/// A lane, or the hidden columns list, only fades out when it leaves.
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

/// One entry of the board's row: a shown lane, or the hidden columns list.
#[derive(Clone, Copy, PartialEq)]
enum Entry {
    Lane(LaneId),
    HiddenColumns,
}

/// The counts the header and the filter pill show.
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

/// The folded lanes, in the order of the board.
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

/// The cards of a lane the filters keep, in the lane's order.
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

/// The cards of the shown lanes the filters hide, none without filters.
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

/// The lane a droppable stands for: a row of the hidden columns list, a
/// lane, or a card's lane.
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

/// A task created while filters are on takes the filtered values, so it
/// stays in sight.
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

/// Todo when it is shown, else the first lane shown.
fn default_composer_lane_of(hidden_lane_ids: &[LaneId]) -> Option<LaneId> {
    let visible_lanes = visible_lanes_of(hidden_lane_ids);
    let has_todo = visible_lanes.contains(&LaneId::Todo);
    if has_todo {
        return Some(LaneId::Todo);
    }
    visible_lanes.first().copied()
}

/// The actions of a lane: hiding it.
#[component]
fn LaneMenu(lane: LaneId, on_hide: Callback<LaneId>) -> impl IntoView {
    let meta = lane.meta();
    let trigger_label = format!("Actions for the {} column", meta.label);
    let ghost_class = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&ghost_class, "text-muted-foreground"]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=trigger_label>
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-44">
                <DropdownMenuItem on_click=move |_| on_hide.run(lane)>
                    <EyeOffIcon />
                    "Hide column"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// A lane, or the hidden columns list, in the board's row. It fades out
/// when it leaves, and the others slide into its place.
#[component]
fn BoardEntry(presence: PresenceRow, class: &'static str, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, LANE_PRESENCE);
    // A lane at rest has no style, and React writes no attribute for it.
    let style = move || {
        let look = presence.style();
        let has_look = !look.is_empty();
        has_look.then_some(look)
    };
    view! {
        <div {..custom_attribute("style", style)} class=class node_ref=presence.node()>
            {children()}
        </div>
    }
}

/// A team board with filters: cards the filters leave out step aside, a
/// floating pill counts them, and lanes fold into a hidden columns list
/// that still takes dropped cards.
#[component]
pub fn Boards02() -> impl IntoView {
    let columns = RwSignal::new(first_columns());
    let tasks = RwSignal::new(first_tasks());
    let filters = RwSignal::new(initial_filters());
    let hidden_lane_ids = RwSignal::new(INITIAL_HIDDEN_LANES.to_vec());
    let target_lane_id = RwSignal::new(None::<LaneId>);
    let composer_lane_id = RwSignal::new(None::<LaneId>);
    let new_task_ids = RwSignal::new(HashSet::<String>::new());
    let snapshot = StoredValue::new(None::<Columns>);
    let last_over_id = StoredValue::new(None::<String>);
    let moved_lane = StoredValue::new(false);
    let highest_number = tasks.with_untracked(highest_number_of);
    let next_number = StoredValue::new(highest_number + 1);
    let drag_x = StoredValue::new(ValueVelocity::new(0.0, now_ms()));
    let should_reduce_motion = use_prefers_reduced_motion();
    let dnd_context_id = use_id();
    let slide = use_layout_slide();

    let counts = Memo::new(move |_| {
        let columns = columns.read();
        let tasks = tasks.read();
        let filters = filters.read();
        let hidden_lane_ids = hidden_lane_ids.read();
        board_counts_of(&columns, &tasks, &filters, &hidden_lane_ids)
    });
    let meta_text = move || meta_text_of(counts.get());
    let hidden_by_filters = Signal::derive(move || hidden_by_filters_of(counts.get()));
    let all_tasks = Signal::derive(move || {
        let columns = columns.read();
        let tasks = tasks.read();
        all_tasks_of(&columns, &tasks)
    });
    let hidden_lanes = Signal::derive(move || hidden_lane_ids.with(|ids| hidden_lanes_of(ids)));
    let drop_animation = Signal::derive(move || drop_animation_of(should_reduce_motion.get()));

    let entries = Memo::new(move |_| hidden_lane_ids.with(|ids| entries_of(ids)));
    let drawn = RwSignal::new(entries.get_untracked());
    // Effects run after mount, and never on the server. The entries are
    // measured before the page shows the new row, then slide there.
    Effect::new(move |_| {
        let next = entries.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(SPRING, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(drawn, entry_key_of, PresenceMode::PopLayout);

    let collision = Callback::new(move |args: CollisionArgs| {
        let hits = columns.with_untracked(|columns| detect_board_collision(&args, columns));
        if let Some(first) = hits.first() {
            last_over_id.set_value(Some(first.id.clone()));
            return hits;
        }
        if moved_lane.get_value() {
            last_over_id.set_value(Some(args.active.clone()));
        }
        let Some(id) = last_over_id.get_value() else {
            return Vec::new();
        };
        vec![Collision { id, value: 0.0 }]
    });

    let announcements = Announcements {
        on_drag_start: Callback::new(move |event: DragEvent| {
            let lane = columns.with_untracked(|columns| lane_of(columns, &event.active));
            let number = tasks.with_untracked(|tasks| number_of(tasks, &event.active));
            let lane_label = lane_label_of(lane);
            format!("Picked up {number} in {lane_label}")
        }),
        on_drag_over: Callback::new(move |event: DragEvent| {
            let number = tasks.with_untracked(|tasks| number_of(tasks, &event.active));
            let Some(over) = event.over else {
                return format!("{number} is no longer over a lane");
            };
            let lane = columns.with_untracked(|columns| over_lane_of(columns, &over.id));
            let lane_label = lane_label_of(lane);
            format!("{number} is over {lane_label}")
        }),
        on_drag_end: Callback::new(move |event: DragEvent| {
            let lane = columns.with_untracked(|columns| dropped_lane_of(columns, &event));
            let number = tasks.with_untracked(|tasks| number_of(tasks, &event.active));
            let lane_label = lane_label_of(lane);
            format!("{number} dropped in {lane_label}")
        }),
        on_drag_cancel: Callback::new(move |event: DragEvent| {
            let number = tasks.with_untracked(|tasks| number_of(tasks, &event.active));
            format!("Moving {number} was cancelled")
        }),
    };

    let handle_drag_start = move |event: DragEvent| {
        let current = columns.get_untracked();
        let lane = lane_of(&current, &event.active);
        snapshot.set_value(Some(current));
        let now = now_ms();
        drag_x.update_value(|drag_x| drag_x.set(0.0, now));
        target_lane_id.set(lane);
        composer_lane_id.set(None);
    };

    let handle_drag_move = move |event: DragEvent| {
        let now = now_ms();
        drag_x.update_value(|drag_x| drag_x.set(event.delta.x, now));
    };

    let handle_drag_over = move |event: DragEvent| {
        let Some(over) = &event.over else {
            return;
        };
        let hidden_lane = hidden_lane_of(&over.id);
        if hidden_lane.is_some() {
            target_lane_id.set(hidden_lane);
            return;
        }
        let current = columns.get_untracked();
        let over_lane = target_lane_of(&current, &over.id);
        target_lane_id.set(over_lane);
        let from_lane = lane_of(&current, &event.active);
        let is_other_lane = from_lane != over_lane;
        if !is_other_lane {
            return;
        }
        moved_lane.set_value(true);
        let next = move_across_lanes(&current, &event, over);
        columns.set(next);
        // The card has just changed lanes: for one frame, a pointer that hits
        // nothing keeps it where it went.
        request_animation_frame(move || moved_lane.set_value(false));
    };

    let handle_drag_end = move |event: DragEvent| {
        target_lane_id.set(None);
        snapshot.set_value(None);
        let Some(over) = &event.over else {
            return;
        };
        let current = columns.get_untracked();
        let hidden_lane = hidden_lane_of(&over.id);
        if let Some(hidden_lane) = hidden_lane {
            let next = move_to_lane_end(&current, &event.active, hidden_lane);
            columns.set(next);
            return;
        }
        let next = reorder_in_lane(&current, &event.active, &over.id);
        columns.set(next);
    };

    let handle_drag_cancel = move |_: DragEvent| {
        let saved = snapshot.get_value();
        if let Some(saved) = saved {
            columns.set(saved);
        }
        snapshot.set_value(None);
        target_lane_id.set(None);
    };

    let open_composer = Callback::new(move |lane: LaneId| composer_lane_id.set(Some(lane)));
    let close_composer = Callback::new(move |_: ()| composer_lane_id.set(None));
    let create_task = Callback::new(move |(lane, title): (LaneId, String)| {
        let task_number = next_number.get_value();
        next_number.set_value(task_number + 1);
        let task = filters.with_untracked(|filters| draft_task_of(task_number, title, filters));
        let task_id = task.id.clone();
        tasks.update(|tasks| {
            tasks.insert(task_id.clone(), task);
        });
        new_task_ids.update(|ids| {
            ids.insert(task_id.clone());
        });
        columns.update(|columns| columns[lane as usize].push(task_id));
    });
    let hide_lane = Callback::new(move |lane: LaneId| {
        hidden_lane_ids.update(|ids| ids.push(lane));
        composer_lane_id.set(None);
    });
    let show_lane = Callback::new(move |lane: LaneId| {
        hidden_lane_ids.update(|ids| ids.retain(|id| *id != lane));
    });
    let change_filters = Callback::new(move |next: Filters| filters.set(next));
    let clear_filters = Callback::new(move |_: ()| filters.set(Filters::default()));
    let open_default_composer = move |_: ev::MouseEvent| {
        let lane = hidden_lane_ids.with_untracked(|ids| default_composer_lane_of(ids));
        if lane.is_some() {
            composer_lane_id.set(lane);
        }
    };

    let lane_view = move |lane: LaneId| {
        let task_ids = Memo::new(move |_| {
            let columns = columns.read();
            let tasks = tasks.read();
            let filters = filters.read();
            filtered_ids_of(&columns[lane as usize], &tasks, &filters)
        });
        let empty_line =
            Signal::derive(move || columns.with(|columns| empty_line_of(columns, lane)));
        let is_target = Signal::derive(move || target_lane_id.get() == Some(lane));
        let is_composer_open = Signal::derive(move || composer_lane_id.get() == Some(lane));
        let menu = move || view! { <LaneMenu lane=lane on_hide=hide_lane /> };
        view! {
            <BoardLane
                lane=lane
                task_ids=task_ids
                tasks=tasks
                new_task_ids=new_task_ids
                is_target=is_target
                is_composer_open=is_composer_open
                empty_line=empty_line
                menu=menu
                on_open_composer=open_composer
                on_close_composer=close_composer
                on_create_task=create_task
            />
        }
    };
    let entry_view = move |entry: Entry, presence: PresenceRow| match entry {
        Entry::Lane(lane) => view! {
            <BoardEntry presence=presence class="flex max-h-full">
                {lane_view(lane)}
            </BoardEntry>
        }
        .into_any(),
        Entry::HiddenColumns => view! {
            <BoardEntry presence=presence class="flex">
                <HiddenColumns
                    lanes=hidden_lanes
                    columns=columns
                    target_lane_id=target_lane_id
                    on_show=show_lane
                />
            </BoardEntry>
        }
        .into_any(),
    };

    view! {
        <div class="bg-background text-foreground flex h-dvh min-h-0 w-full flex-col">
            <div class="hairline-b border-border flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6">
                <div class="flex min-w-0 items-baseline gap-2">
                    <h1 class="truncate text-lg font-semibold">{format!("{TEAM_NAME} board")}</h1>
                    <span class="text-muted-foreground text-xs tabular-nums">{meta_text}</span>
                </div>
                <div class="ml-auto flex items-center gap-2">
                    <FilterMenu tasks=all_tasks filters=filters on_change=change_filters />
                    <Button on_click=open_default_composer>
                        <PlusIcon />
                        "Create task"
                    </Button>
                </div>
            </div>
            <DndContext
                id=dnd_context_id
                sensors=SENSORS
                collision=collision
                announcements=announcements
                instructions=SCREEN_READER_INSTRUCTIONS
                on_drag_start=handle_drag_start
                on_drag_move=handle_drag_move
                on_drag_over=handle_drag_over
                on_drag_end=handle_drag_end
                on_drag_cancel=handle_drag_cancel
            >
                <div class="relative flex min-h-0 flex-1 flex-col">
                    <div class="min-h-0 flex-1 overflow-x-auto overscroll-x-contain max-md:snap-x max-md:snap-proximity max-md:scroll-px-4">
                        <div
                            class="flex h-full w-max items-start gap-3 px-4 py-3 md:px-6"
                            node_ref=slide.node()
                        >
                            <For each=move || rows.rows() key=|row| row.key let:row>
                                {entry_view(row.item, row.presence)}
                            </For>
                        </div>
                    </div>
                    <FilterPill hidden_count=hidden_by_filters on_clear=clear_filters />
                </div>
                <DragOverlay drop_animation=drop_animation let:id>
                    <OverlayCard task=tasks.with_untracked(|tasks| tasks[&id].clone()) drag_x=drag_x />
                </DragOverlay>
            </DndContext>
        </div>
    }
}
