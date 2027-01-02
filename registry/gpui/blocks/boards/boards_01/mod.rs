pub mod board_lane;
pub mod board_moves;
pub mod card_parts;
pub mod data;
pub mod drag_overlay_card;

use std::collections::{HashMap, HashSet};

use ndekoui_gpui::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, sortable_keyboard_coordinates,
};
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::ValueVelocity;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};

use crate::components::ui::button::Button;

use self::board_lane::BoardLane;
use self::board_moves::{
    detect_board_collision, lane_of, move_across_lanes, reorder_in_lane, target_lane_of,
};
use self::data::{
    Columns, IssueType, LANES, LaneId, Priority, TASK_PREFIX, TEAM_NAME, Task, first_columns,
    first_tasks,
};
use self::drag_overlay_card::OverlayCard;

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

const DEFAULT_COMPOSER_LANE: LaneId = LaneId::Todo;

const EMPTY_LINE: &str = "Drop a task here or create one";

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

fn meta_text_of(columns: &Columns, tasks: &HashMap<String, Task>) -> String {
    let lanes = columns.iter();
    let all_task_ids: Vec<&String> = lanes.flatten().collect();
    let tracked = all_task_ids
        .iter()
        .filter(|task_id| tasks[task_id.as_str()].is_tracked);
    let tracked_count = tracked.count();
    let task_count_text = count_label(all_task_ids.len(), "task", "tasks");
    let timer_text = count_label(tracked_count, "timer running", "timers running");
    format!("{task_count_text} · {timer_text}")
}

fn number_of(tasks: &HashMap<String, Task>, task_id: &str) -> String {
    tasks[task_id].number.clone()
}

fn new_task_of(task_number: u32, title: String) -> Task {
    Task {
        id: format!("task-{task_number}"),
        number: format!("{TASK_PREFIX}-{task_number}"),
        title,
        issue_type: IssueType::Task,
        priority: Priority::Medium,
        size: None,
        labels: Vec::new(),
        assignee_ids: Vec::new(),
        estimate_minutes: 0,
        worked_minutes: 0,
        is_tracked: false,
    }
}

async fn settle_moved_lane(moved_lane: CopyValue<bool>) {
    let mut frames = Frames::start();
    frames.next().await;
    moved_lane.set(false);
}

pub struct Boards01 {
    key: Key,
}

component!(Boards01);
ndekoui_gpui::default_new!(Boards01);

#[allow(dead_code)]
impl Boards01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Boards01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let columns = use_signal(window, cx, first_columns);
        let tasks = use_signal(window, cx, first_tasks);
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

        let meta_text = meta_text_of(&columns.read(), &tasks.read());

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
                let lane = target_lane_of(&columns.peek(), &over.id);
                let lane_label = lane_label_of(lane);
                format!("{number} is over {lane_label}")
            }
        });
        let on_drag_end_spoken = use_callback(window, cx, {
            let columns = columns.clone();
            let tasks = tasks.clone();
            move |event: DragEvent| {
                let lane = lane_of(&columns.peek(), &event.active);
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
            let new_task_ids = new_task_ids.clone();
            let tasks = tasks.clone();
            move |(lane, title): (LaneId, String)| {
                let task_number = next_number.cloned();
                next_number.set(task_number + 1);
                let task = new_task_of(task_number, title);
                let task_id = task.id.clone();
                tasks.write().insert(task_id.clone(), task);
                new_task_ids.write().insert(task_id.clone());
                columns.write()[lane as usize].push(task_id);
            }
        });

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
                        Button::new()
                            .look(Look::new().ml_auto())
                            .on_click({
                                let composer_lane_id = composer_lane_id.clone();
                                move |_| composer_lane_id.set(Some(DEFAULT_COMPOSER_LANE))
                            })
                            .child(PlusIcon::new())
                            .child("Create task"),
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
                                    .children(LANES.iter().map(|lane| {
                                        BoardLane::new(
                                            lane.id,
                                            columns.read()[lane.id as usize].clone(),
                                            tasks,
                                            new_task_ids,
                                        )
                                        .key(lane.label)
                                        .is_target(target_lane_id() == Some(lane.id))
                                        .is_composer_open(composer_lane_id() == Some(lane.id))
                                        .empty_line(EMPTY_LINE)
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
                                    })),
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
