pub mod board_lane;
pub mod board_moves;
pub mod card_parts;
pub mod data;
pub mod drag_overlay_card;

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use ndekoui_dioxus::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, sortable_keyboard_coordinates,
};
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::ValueVelocity;
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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

/// The card has just changed lanes: for one frame, a pointer that hits
/// nothing keeps it where it went.
async fn settle_moved_lane(mut moved_lane: CopyValue<bool>) {
    let mut frames = Frames::start();
    frames.next().await;
    moved_lane.set(false);
}

/// A team board: five lanes of task cards that move between lanes and
/// within one by pointer, touch or keyboard, a card that leans with the
/// drag, and a composer at the foot of each lane.
#[component]
pub fn Boards01() -> Element {
    let mut columns = use_signal(first_columns);
    let mut tasks = use_signal(first_tasks);
    let mut target_lane_id = use_signal(|| None::<LaneId>);
    let mut composer_lane_id = use_signal(|| None::<LaneId>);
    let mut new_task_ids = use_signal(HashSet::<String>::new);
    let mut snapshot = use_hook(|| CopyValue::new(None::<Columns>));
    let mut last_over_id = use_hook(|| CopyValue::new(None::<String>));
    let mut moved_lane = use_hook(|| CopyValue::new(false));
    let mut next_number = use_hook(|| {
        let highest = highest_number_of(&tasks.peek());
        CopyValue::new(highest + 1)
    });
    let mut drag_x = use_hook(|| CopyValue::new(ValueVelocity::new(0.0, now_ms())));
    let should_reduce_motion = use_prefers_reduced_motion();
    let dnd_context_id = use_id();

    let meta_text = meta_text_of(&columns.read(), &tasks.read());

    let collision = use_callback(move |args: CollisionArgs| {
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
    });

    let on_drag_start_spoken = use_callback(move |event: DragEvent| {
        let lane = lane_of(&columns.peek(), &event.active);
        let number = number_of(&tasks.peek(), &event.active);
        let lane_label = lane_label_of(lane);
        format!("Picked up {number} in {lane_label}")
    });
    let on_drag_over_spoken = use_callback(move |event: DragEvent| {
        let number = number_of(&tasks.peek(), &event.active);
        let Some(over) = event.over else {
            return format!("{number} is no longer over a lane");
        };
        let lane = target_lane_of(&columns.peek(), &over.id);
        let lane_label = lane_label_of(lane);
        format!("{number} is over {lane_label}")
    });
    let on_drag_end_spoken = use_callback(move |event: DragEvent| {
        let lane = lane_of(&columns.peek(), &event.active);
        let number = number_of(&tasks.peek(), &event.active);
        let lane_label = lane_label_of(lane);
        format!("{number} dropped in {lane_label}")
    });
    let on_drag_cancel_spoken = use_callback(move |event: DragEvent| {
        let number = number_of(&tasks.peek(), &event.active);
        format!("Moving {number} was cancelled")
    });
    let announcements = Announcements {
        on_drag_start: on_drag_start_spoken,
        on_drag_over: on_drag_over_spoken,
        on_drag_end: on_drag_end_spoken,
        on_drag_cancel: on_drag_cancel_spoken,
    };

    let handle_drag_start = move |event: DragEvent| {
        let current = columns.cloned();
        let lane = lane_of(&current, &event.active);
        snapshot.set(Some(current));
        let now = now_ms();
        drag_x.with_mut(|drag_x| drag_x.set(0.0, now));
        target_lane_id.set(lane);
        composer_lane_id.set(None);
    };

    let handle_drag_move = move |event: DragEvent| {
        let now = now_ms();
        drag_x.with_mut(|drag_x| drag_x.set(event.delta.x, now));
    };

    let handle_drag_over = move |event: DragEvent| {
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
    };

    let handle_drag_end = move |event: DragEvent| {
        target_lane_id.set(None);
        snapshot.set(None);
        let Some(over) = &event.over else {
            return;
        };
        let current = columns.cloned();
        let next = reorder_in_lane(&current, &event.active, &over.id);
        columns.set(next);
    };

    let handle_drag_cancel = move |_: DragEvent| {
        let saved = snapshot.cloned();
        if let Some(saved) = saved {
            columns.set(saved);
        }
        snapshot.set(None);
        target_lane_id.set(None);
    };

    let open_composer = use_callback(move |lane: LaneId| composer_lane_id.set(Some(lane)));
    let close_composer = use_callback(move |_: ()| composer_lane_id.set(None));
    let create_task = use_callback(move |(lane, title): (LaneId, String)| {
        let task_number = next_number.cloned();
        next_number.set(task_number + 1);
        let task = new_task_of(task_number, title);
        let task_id = task.id.clone();
        tasks.write().insert(task_id.clone(), task);
        new_task_ids.write().insert(task_id.clone());
        columns.write()[lane as usize].push(task_id);
    });

    rsx! {
        div { class: "bg-background text-foreground flex h-dvh min-h-0 w-full flex-col",
            div { class: "hairline-b border-border flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h1 { class: "truncate text-lg font-semibold", "{TEAM_NAME} board" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{meta_text}" }
                }
                Button {
                    onclick: move |_| composer_lane_id.set(Some(DEFAULT_COMPOSER_LANE)),
                    class: "ml-auto",
                    PlusIcon {}
                    "Create task"
                }
            }
            DndContext {
                id: dnd_context_id,
                sensors: SENSORS,
                collision,
                announcements,
                instructions: SCREEN_READER_INSTRUCTIONS,
                on_drag_start: handle_drag_start,
                on_drag_move: handle_drag_move,
                on_drag_over: handle_drag_over,
                on_drag_end: handle_drag_end,
                on_drag_cancel: handle_drag_cancel,
                div { class: "min-h-0 flex-1 overflow-x-auto overscroll-x-contain max-md:snap-x max-md:snap-proximity max-md:scroll-px-4",
                    div { class: "flex h-full w-max items-start gap-3 px-4 py-3 md:px-6",
                        for lane in LANES.iter() {
                            BoardLane {
                                key: "{lane.label}",
                                lane: lane.id,
                                task_ids: columns.read()[lane.id as usize].clone(),
                                tasks,
                                new_task_ids,
                                is_target: target_lane_id() == Some(lane.id),
                                is_composer_open: composer_lane_id() == Some(lane.id),
                                empty_line: EMPTY_LINE,
                                on_open_composer: open_composer,
                                on_close_composer: close_composer,
                                on_create_task: create_task,
                            }
                        }
                    }
                }
                DragOverlay {
                    drop_animation: drop_animation_of(should_reduce_motion()),
                    render: move |id: String| {
                        let task = tasks.read()[&id].clone();
                        rsx! {
                            OverlayCard { task, drag_x }
                        }
                    },
                }
            }
        }
    }
}
