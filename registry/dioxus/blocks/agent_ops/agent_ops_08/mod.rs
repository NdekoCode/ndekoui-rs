pub mod data;
pub mod lane;
pub mod session;
pub mod task_card;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::{
    Activation, CollisionArgs, DEFAULT_DROP_ANIMATION, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, pointer_within,
};
use ndekoui_dioxus::motion::use_travel_group;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::format_cost;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{LANES, LaneId, RUN_TITLE, lane_id_of, lane_label_of, task_id_of};
use self::lane::BoardLane;
use self::session::{
    BoardAction, BoardState, LastMove, REWORK_MS, REWORK_USD, placement_of, session, task_by_id,
    tasks_in,
};
use self::task_card::{CARD_SURFACE, TaskCardBody};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: None,
};

const GRID: &str = "grid grid-cols-1 gap-6 @3xl:min-h-[30rem] @3xl:grid-cols-3 @3xl:gap-3";

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

fn total_cost_of(state: &BoardState) -> f64 {
    let mut total = 0.0;
    for task in &state.tasks {
        total += task.cost_usd;
    }
    total
}

fn tasks_word_of(count: usize) -> String {
    if count == 1 {
        return "1 task".to_string();
    }
    format!("{count} tasks")
}

fn meta_of(state: &BoardState) -> String {
    let tasks_word = tasks_word_of(state.tasks.len());
    let total = total_cost_of(state);
    let total_cost = format_cost(total);
    format!("{tasks_word} · {total_cost} so far")
}

fn move_line_of(last_move: Option<LastMove>) -> String {
    let Some(last_move) = last_move else {
        return String::new();
    };
    let label = lane_label_of(last_move.lane);
    format!("{} moved to {label}", last_move.title)
}

/// The drop glides the card to its new place; reduced motion puts it there
/// at once.
fn drop_animation_of(should_reduce_motion: bool) -> Option<DropAnimation> {
    if should_reduce_motion {
        return None;
    }
    Some(DEFAULT_DROP_ANIMATION)
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// The copy of the dragged card that follows the pointer.
fn overlay_of(state: &BoardState, id: &str) -> Element {
    let Some(task) = task_by_id(state, id) else {
        return rsx! {};
    };
    let class = cn(&[CARD_SURFACE, "cursor-grabbing"]);
    rsx! {
        div { class,
            TaskCardBody { task: task.clone(), is_overlay: true }
        }
    }
}

/// A board of an agent run: tasks wait in Running, Needs review and Done.
/// A person approves or sends back a task, drags a card to another lane or
/// moves it from its menu, and an agent reworks a task sent back.
#[component]
pub fn AgentOps08() -> Element {
    let session = use_session(session());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let group = use_travel_group();
    let dnd_id = use_id();
    let placement = placement_of(&state);
    let meta = meta_of(&state);
    let move_line = move_line_of(state.last_move);
    let message = spoken_unless(is_autoplaying, &move_line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let reduce = should_reduce_motion();
    let drop_animation = drop_animation_of(reduce);
    // An agent takes a task that came back to Running, reworks it and asks
    // again.
    let rework_if_running = move |id: &'static str, lane: LaneId| {
        if lane != LaneId::Running {
            return;
        }
        let resubmit = move || session.act(BoardAction::Submitted(id, REWORK_USD));
        timeouts.schedule(resubmit, REWORK_MS);
    };
    let approve = move |id: &'static str| session.act(BoardAction::Approved(id));
    let send_back = move |(id, note): (&'static str, String)| {
        session.act(BoardAction::SentBack(id, note));
        rework_if_running(id, LaneId::Running);
    };
    let move_task = move |(id, to): (&'static str, LaneId)| {
        session.act(BoardAction::Moved(id, to));
        rework_if_running(id, to);
        let selector = format!("[data-card-menu=\"{id}\"]");
        focus_later(session.mark(), &selector);
    };
    let end_drag = move |event: DragEvent| {
        let Some(over) = event.over else {
            return;
        };
        let Some(to) = lane_id_of(&over.id) else {
            return;
        };
        let Some(id) = task_id_of(&event.active) else {
            return;
        };
        session.act(BoardAction::Dropped(id, to));
        rework_if_running(id, to);
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-5xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-lg font-semibold text-balance", "{RUN_TITLE}" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs tabular-nums",
                                "{meta}"
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the run",
                        }
                    }

                    DndContext {
                        id: dnd_id,
                        sensors: SENSORS,
                        collision: move |args: CollisionArgs| pointer_within(&args),
                        on_drag_end: end_drag,
                        div { class: GRID,
                            for lane in LANES.iter() {
                                BoardLane {
                                    key: "{lane.id.value()}",
                                    lane,
                                    tasks: tasks_in(&state, lane.id),
                                    placement: placement.clone(),
                                    group,
                                    pressed,
                                    on_approve: approve,
                                    on_send_back: send_back,
                                    on_move: move_task,
                                }
                            }
                        }
                        DragOverlay {
                            drop_animation,
                            render: move |id: String| overlay_of(&session.state(), &id),
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
