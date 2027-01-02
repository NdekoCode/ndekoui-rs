pub mod canvas;
pub mod data;
pub mod layout;
pub mod node_card;
pub mod pipeline;
pub mod session;
pub mod use_is_phone;
pub mod use_pan_zoom;
pub mod wires;
pub mod zoom_control;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::PlayIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::canvas::Canvas;
use self::data::{NODES, NodeId, PIPELINE_NAME, PORT_TYPES, PortType, node_of, type_word_of};
use self::layout::{Orientation, layout_of};
use self::session::{GraphAction, GraphState, RunStatus, phase_of, session};
use self::use_is_phone::use_is_phone;
use self::wires::type_color_of;

const REFUSAL_MS: u64 = 2400;

const CANVAS_HINT: &str = "Drag from the port on the way out of a node to another node to connect them. The port on the way in of a node opens the list of nodes that can feed it. A wire only joins two ports of the same type.";

fn run_labels() -> MorphLabels {
    MorphLabels::new("Run pipeline", "Running", "Run pipeline")
}

fn orientation_of(is_phone: Option<bool>) -> Orientation {
    if is_phone == Some(true) {
        return Orientation::Down;
    }
    Orientation::Across
}

fn morph_of(is_busy: bool) -> MorphState {
    if is_busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn has_status(state: &GraphState, id: NodeId, status: RunStatus) -> bool {
    let run = state.run_of(id);
    run.status == status
}

fn count_of(state: &GraphState, status: RunStatus) -> usize {
    let matching = NODES
        .iter()
        .filter(|node| has_status(state, node.id, status));
    matching.count()
}

fn ran_word_of(count: usize) -> String {
    if count == 1 {
        return "1 node ran".to_string();
    }
    format!("{count} nodes ran")
}

fn run_line_of(state: &GraphState, running_id: Option<NodeId>) -> String {
    if let Some(id) = running_id {
        let title = node_of(id).title;
        return format!("Running {title}");
    }
    let failed = NODES
        .iter()
        .find(|node| has_status(state, node.id, RunStatus::Failed));
    let skipped = count_of(state, RunStatus::Skipped);
    if let Some(node) = failed {
        return format!("{} failed, {skipped} skipped", node.title);
    }
    let done = count_of(state, RunStatus::Done);
    let cached = count_of(state, RunStatus::Cached);
    let ran = done + cached + skipped;
    if ran == 0 {
        return "Not run yet".to_string();
    }
    let mut parts = vec![ran_word_of(done)];
    if cached > 0 {
        parts.push(format!("{cached} from cache"));
    }
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    parts.join(", ")
}

fn legend_entry_of(port_type: PortType) -> AnyElement {
    let color = type_color_of(port_type);
    let line_style = Look::new().bg(color);
    let word = type_word_of(port_type);
    div()
        .id(word)
        .look(Look::new().flex().items_center().gap_1p5())
        .child(div().look(cn([line_style, Look::new().h_0p5().w_4().rounded_full()])))
        .child(word)
        .into_any_element()
}

struct Legend {
    key: Key,
}

component!(Legend);

impl Legend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Legend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let entries = PORT_TYPES.into_iter().map(legend_entry_of);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .role(Role::List)
            .aria_label("What each wire carries")
            .children(entries)
    }
}

pub struct Workflows02 {
    key: Key,
}

component!(Workflows02);
ndekoui_gpui::default_new!(Workflows02);

#[allow(dead_code)]
impl Workflows02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Workflows02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let (cell, is_phone) = use_is_phone(window, cx);
        let is_visible = use_document_visible(window, cx);
        let hint_id = use_id(window, cx);
        let round = use_signal(window, cx, || 0_u32);
        let phase = use_memo(window, cx, {
            let session = session.clone();
            move || {
                let state = session.state();
                phase_of(&state)
            }
        });
        let refused_id = use_memo(window, cx, {
            let session = session.clone();
            move || {
                let state = session.state();
                state.refused.map(|refused| refused.id)
            }
        });
        let is_on_screen = use_memo(window, cx, {
            let session = session.clone();
            move || session.is_in_view() && is_visible()
        });
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let orientation = orientation_of(is_phone());
        let is_laid_out = is_phone().is_some();
        let layout = layout_of(&state.wires, orientation);
        let current_phase = phase();
        let phase_id = current_phase.map(|phase| phase.id);
        let is_busy = current_phase.is_some();
        let run_line = run_line_of(&state, phase_id);
        let can_replay = session.is_finished() && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.notice).to_string();
        let is_run_pressed = pressed == Some("run");
        let run_look = pressed_solid_of(is_run_pressed);
        let canvas_label = format!("Canvas of {PIPELINE_NAME}");

        use_cleanup_effect(window, cx, {
            let is_on_screen = is_on_screen.clone();
            let session = session.clone();
            move || {
                let Some(current) = phase() else {
                    return;
                };
                if !is_on_screen() {
                    return;
                }
                let token = current.token;
                let end = {
                    let session = session.clone();
                    move || session.act(GraphAction::PhaseEnded { token })
                };
                let timer = start_timeout(end, current.ms);
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                let Some(id) = refused_id() else {
                    return;
                };
                if !is_on_screen() {
                    return;
                }
                let clear = {
                    let session = session.clone();
                    move || session.act(GraphAction::RefusalCleared { id })
                };
                let timer = start_timeout(clear, REFUSAL_MS);
                on_cleanup(move || timer.clear());
            }
        });

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .flex()
                        .h(vh(100.0))
                        .min_h(rems(38.0))
                        .w_full()
                        .flex_col()
                        .overflow_hidden(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .min_h_0()
                                .w_full()
                                .max_w(rems(80.0))
                                .flex_1()
                                .flex_col()
                                .gap_3()
                                .p_3()
                                .at_container(px(768.0), |look| look.gap_4().p_4()),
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
                                                        .truncate()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(PIPELINE_NAME),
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
                                                .child(
                                                    Swap::new()
                                                        .swap_key(run_line.clone())
                                                        .content(move || run_line.clone()),
                                                )
                                                .child(
                                                    Badge::new()
                                                        .variant(BadgeVariant::Secondary)
                                                        .child("Illustrative"),
                                                ),
                                        ),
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
                                            ReplayButton::new()
                                                .is_shown(can_replay)
                                                .on_replay({
                                                    let round = round.clone();
                                                    let session = session.clone();
                                                    move |_| {
                                                        session.restart();
                                                        let next = round() + 1;
                                                        round.set(next);
                                                    }
                                                })
                                                .label("Replay the demo"),
                                        )
                                        .child(
                                            MorphButton::new()
                                                .look(run_look)
                                                .r#type("button")
                                                .state(morph_of(is_busy))
                                                .labels(run_labels())
                                                .idle_icon(move || {
                                                    PlayIcon::new().into_any_element()
                                                })
                                                .on_click({
                                                    let session = session.clone();
                                                    move |_| session.act(GraphAction::Ran)
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .group("canvas")
                                        .bg(theme().foreground.opacity(0.03))
                                        .relative()
                                        .min_h_0()
                                        .flex_1()
                                        .overflow_hidden()
                                        .rounded(theme().radius_xl),
                                )
                                .children([round()].into_iter().flat_map(|current_round| {
                                    Canvas::new(layout.clone(), orientation, state.clone())
                                        .key(current_round.to_string())
                                        .is_laid_out(is_laid_out)
                                        .label(canvas_label.clone())
                                        .subject("the pipeline")
                                        .hint_id(hint_id.clone())
                                        .when_some(phase_id, |parent, running_id| {
                                            parent.running_id(running_id)
                                        })
                                        .is_demonstrating(is_autoplaying)
                                        .when_some(pressed, |parent, pressed| {
                                            parent.pressed(pressed)
                                        })
                                        .on_action({
                                            let session = session.clone();
                                            move |action: GraphAction| session.act(action)
                                        })
                                        .on_run({
                                            let session = session.clone();
                                            move |_| session.act(GraphAction::Ran)
                                        })
                                        .roots(window, cx)
                                }))
                                .child(div().look(Look::new().sr_only()).child(CANVAS_HINT))
                                .child(cell.probe()),
                        )
                        .child(Legend::new()),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
