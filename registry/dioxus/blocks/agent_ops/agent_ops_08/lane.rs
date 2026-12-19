use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::{use_draggable, use_droppable};
use ndekoui_dioxus::motion::{TravelGroup, use_layout_slide, use_position_travel};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::data::{Lane, LaneId};
use super::session::Task;
use super::task_card::{TaskCardBody, card_class_of};
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::spring_of;

const LANE: &str =
    "flex flex-col gap-2 rounded-xl transition-[background-color,box-shadow] duration-150 @3xl:p-2";

const DOT: &str = "size-2 shrink-0 rounded-full";

const COUNT: &str = "bg-foreground/[0.06] text-muted-foreground inline-flex h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs";

const EMPTY_SLOT: &str = "hairline-border text-muted-foreground flex min-h-16 items-center justify-center rounded-lg border-dashed px-3 py-2 text-center text-xs transition-colors duration-150";

const CARD_GRAB: &str = "cursor-grab touch-manipulation select-none active:cursor-grabbing";

fn dot_class_of(lane: LaneId) -> &'static str {
    match lane {
        LaneId::Running => "bg-info",
        LaneId::Review => "bg-warning",
        LaneId::Done => "bg-success",
    }
}

fn tasks_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

/// The ring shows the target at every width; the tray only exists side by
/// side.
fn lane_tone_of(is_target: bool) -> &'static str {
    if is_target {
        return "ring-primary/25 ring-2 @3xl:bg-primary/[0.06]";
    }
    "ring-0 ring-transparent @3xl:bg-foreground/[0.03]"
}

fn slot_tone_of(is_target: bool) -> &'static str {
    if is_target {
        return "border-primary/40";
    }
    "border-foreground/20"
}

/// A card that changes lane keeps its layout id, so it travels to its new
/// place. A card a person dropped takes a new one: it is already where it
/// was let go.
#[component]
fn DraggableCard(
    task: Task,
    group: TravelGroup,
    pressed: Option<&'static str>,
    on_approve: EventHandler<&'static str>,
    on_send_back: EventHandler<(&'static str, String)>,
    on_move: EventHandler<(&'static str, LaneId)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = spring_of(reduce);
    let layout_id = format!("{}:{}", task.id, task.drops);
    let card_group = group.part(&layout_id);
    let moved = use_position_travel(card_group, travel);
    let draggable = use_draggable(task.id.to_string());
    let is_dragging = draggable.is_dragging();
    let look = card_class_of(is_dragging);
    let card_class = cn(&[CARD_GRAB, &look]);
    rsx! {
        li {
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            class: "relative",
            div {
                "data-ndekoui-dnd": draggable.mark(),
                "data-ndekoui-dnd-handle": draggable.handle_mark(),
                class: card_class,
                TaskCardBody {
                    task,
                    pressed,
                    on_approve,
                    on_send_back,
                    on_move,
                }
            }
        }
    }
}

/// A lane takes a drop anywhere, even when it is empty. On a phone the
/// lanes stack and lose their tray.
#[component]
pub fn BoardLane(
    lane: &'static Lane,
    tasks: Vec<Task>,
    /// Where every task sits: the cards and the header slide when it
    /// changes.
    placement: String,
    group: TravelGroup,
    pressed: Option<&'static str>,
    on_approve: EventHandler<&'static str>,
    on_send_back: EventHandler<(&'static str, String)>,
    on_move: EventHandler<(&'static str, LaneId)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = spring_of(reduce);
    let slide = use_layout_slide();
    let lane_id = lane.id.value();
    let droppable = use_droppable(lane_id.to_string());
    slide.follow(&placement, &travel, reduce);
    let count = tasks.len();
    let is_empty = count == 0;
    let tasks_word = tasks_word_of(count);
    let is_target = droppable.is_over();
    let lane_class = cn(&[LANE, lane_tone_of(is_target)]);
    let slot_class = cn(&[EMPTY_SLOT, slot_tone_of(is_target)]);
    let dot_class = cn(&[DOT, dot_class_of(lane.id)]);
    rsx! {
        section {
            "data-ndekoui-dnd": droppable.mark(),
            "aria-label": lane.label,
            class: lane_class,
            header {
                "data-ndekoui-slide-item": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                class: "flex h-8 items-center gap-2 @3xl:px-1",
                span { "aria-hidden": "true", class: dot_class }
                h2 { class: "text-[13px] font-medium", "{lane.label}" }
                span { class: COUNT,
                    MotionNumber { value: count as f64 }
                    span { class: "sr-only", " {tasks_word}" }
                }
            }
            ul {
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                class: "flex flex-col gap-2",
                for task in tasks.iter() {
                    DraggableCard {
                        key: "{task.id}",
                        task: task.clone(),
                        group,
                        pressed,
                        on_approve,
                        on_send_back,
                        on_move,
                    }
                }
            }
            if is_empty {
                p { class: slot_class, "{lane.empty_line}" }
            }
        }
    }
}
