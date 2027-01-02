pub mod data;
pub mod lane;
pub mod session;
pub mod task_card;

use gpui::Empty;
use ndekoui_gpui::dnd::{
    Activation, CollisionArgs, DEFAULT_DROP_ANIMATION, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, pointer_within,
};
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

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
use self::task_card::{TaskCardBody, card_surface_look};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: None,
};

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(1)
        .gap_6()
        .at_container(px(768.0), |look| {
            look.min_h(rems(30.0)).grid_cols(3).gap_3()
        })
}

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

fn drop_animation_of(should_reduce_motion: bool) -> Option<DropAnimation> {
    if should_reduce_motion {
        return None;
    }
    Some(DEFAULT_DROP_ANIMATION)
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn overlay_of(state: &BoardState, id: &str) -> AnyElement {
    let Some(task) = task_by_id(state, id) else {
        return Empty.into_any_element();
    };
    let look = cn([card_surface_look(), Look::new().cursor_grabbing()]);
    div()
        .look(look)
        .child(TaskCardBody::new(task.clone()).is_overlay(true))
        .into_any_element()
}

pub struct AgentOps08 {
    key: Key,
}

component!(AgentOps08);
ndekoui_gpui::default_new!(AgentOps08);

#[allow(dead_code)]
impl AgentOps08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let group = use_travel_group(window, cx);
        let dnd_id = use_id(window, cx);
        let placement = placement_of(&state);
        let meta = meta_of(&state);
        let move_line = move_line_of(state.last_move);
        let message = spoken_unless(is_autoplaying, &move_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let reduce = should_reduce_motion();
        let drop_animation = drop_animation_of(reduce);
        let rework_if_running = {
            let session = session.clone();
            move |id: &'static str, lane: LaneId| {
                if lane != LaneId::Running {
                    return;
                }
                let resubmit = {
                    let session = session.clone();
                    move || session.act(BoardAction::Submitted(id, REWORK_USD))
                };
                timeouts.schedule(resubmit, REWORK_MS);
            }
        };
        let approve = {
            let session = session.clone();
            move |id: &'static str| session.act(BoardAction::Approved(id))
        };
        let send_back = {
            let rework_if_running = rework_if_running.clone();
            let session = session.clone();
            move |(id, note): (&'static str, String)| {
                session.act(BoardAction::SentBack(id, note));
                rework_if_running(id, LaneId::Running);
            }
        };
        let move_task = {
            let rework_if_running = rework_if_running.clone();
            let session = session.clone();
            move |(id, to): (&'static str, LaneId)| {
                session.act(BoardAction::Moved(id, to));
                rework_if_running(id, to);
                let selector = format!("[data-card-menu=\"{id}\"]");
                focus_later(&selector);
            }
        };
        let end_drag = {
            let session = session.clone();
            move |event: DragEvent| {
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
            }
        };

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(64.0))
                                .flex_col()
                                .gap_4()
                                .p_4()
                                .at_container(px(768.0), |look| look.gap_5().p_8()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_3()
                                        .gap_y_2(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_col()
                                                .gap_0p5(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance(),
                                                )
                                                .child(RUN_TITLE),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .gap_x_2()
                                                        .gap_y_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(meta)
                                                .child(
                                                    Badge::new()
                                                        .variant(BadgeVariant::Secondary)
                                                        .child("Illustrative"),
                                                ),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |_| session.restart()
                                        })
                                        .label("Replay the run"),
                                ),
                        )
                        .child(
                            DndContext::new()
                                .id(dnd_id)
                                .sensors(SENSORS)
                                .collision(move |args: CollisionArgs| pointer_within(&args))
                                .on_drag_end(end_drag)
                                .child(div().look(grid_look()).children(LANES.iter().map(|lane| {
                                    BoardLane::new(lane, tasks_in(&state, lane.id), group)
                                        .key(lane.id.value())
                                        .placement(placement.clone())
                                        .when_some(pressed, |parent, pressed| {
                                            parent.pressed(pressed)
                                        })
                                        .on_approve(approve)
                                        .on_send_back(send_back)
                                        .on_move(move_task)
                                })))
                                .child(DragOverlay::new().drop_animation(drop_animation).render({
                                    let session = session.clone();
                                    move |id: String| overlay_of(&session.state(), &id)
                                })),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
