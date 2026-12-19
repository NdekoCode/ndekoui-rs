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

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::PlayIcon;
use ndekoui_dioxus::use_id;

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

/// How long a refused wire and its reason stay before they leave on their own.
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

/// The last run in one line: what ran, what came from cache, what was left out.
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

fn legend_entry_of(port_type: PortType) -> Element {
    let color = type_color_of(port_type);
    let line_style = format!("background-color:{color}");
    let word = type_word_of(port_type);
    rsx! {
        li { key: "{word}", class: "flex items-center gap-1.5",
            span {
                "aria-hidden": "true",
                style: "{line_style}",
                class: "h-0.5 w-4 rounded-full",
            }
            "{word}"
        }
    }
}

#[component]
fn Legend() -> Element {
    let entries = PORT_TYPES.into_iter().map(legend_entry_of);
    rsx! {
        ul {
            "aria-label": "What each wire carries",
            class: "text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-xs",
            {entries}
        }
    }
}

/// A pipeline editor that answers help-center questions: five nodes wired on a canvas that pans
/// and zooms. A wire is drawn from a port to the next node, or picked from the menu of an input,
/// and only joins ports of the same type. A run follows the wires, serves from cache what did not
/// change, and the demonstration shows a refused wire, a new one, a failed node and its retry.
#[component]
pub fn Workflows02() -> Element {
    let session = use_session(session());
    let (cell, is_phone) = use_is_phone();
    let is_visible = use_document_visible();
    let hint_id = use_id();
    let mut round = use_signal(|| 0_u32);
    let phase = use_memo(move || {
        let state = session.state();
        phase_of(&state)
    });
    let refused_id = use_memo(move || {
        let state = session.state();
        state.refused.map(|refused| refused.id)
    });
    let is_on_screen = use_memo(move || session.is_in_view() && is_visible());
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
    let run_class = pressed_solid_of(is_run_pressed);
    let canvas_label = format!("Canvas of {PIPELINE_NAME}");

    // A run holds its place off screen and in a hidden tab, as the session does: the node it is on
    // starts over on return.
    use_cleanup_effect(move || {
        let Some(current) = phase() else {
            return;
        };
        if !is_on_screen() {
            return;
        }
        let token = current.token;
        let end = move || session.act(GraphAction::PhaseEnded { token });
        let timer = start_timeout(end, current.ms);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        let Some(id) = refused_id() else {
            return;
        };
        if !is_on_screen() {
            return;
        }
        let clear = move || session.act(GraphAction::RefusalCleared { id });
        let timer = start_timeout(clear, REFUSAL_MS);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container flex h-dvh min-h-[38rem] w-full flex-col overflow-hidden",
                div { class: "mx-auto flex min-h-0 w-full max-w-7xl flex-1 flex-col gap-3 p-3 @3xl:gap-4 @3xl:p-4",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "truncate text-lg font-semibold", "{PIPELINE_NAME}" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs tabular-nums",
                                Swap { swap_key: run_line.clone(), "{run_line}" }
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                            ReplayButton {
                                is_shown: can_replay,
                                // A new round starts on a fresh canvas, so the view a person left
                                // does not hide the demonstration.
                                on_replay: move |_| {
                                    session.restart();
                                    let next = round() + 1;
                                    round.set(next);
                                },
                                label: "Replay the demo",
                            }
                            MorphButton {
                                r#type: "button",
                                state: morph_of(is_busy),
                                labels: run_labels(),
                                idle_icon: rsx! {
                                    PlayIcon {}
                                },
                                onclick: move |_| session.act(GraphAction::Ran),
                                class: run_class,
                            }
                        }
                    }

                    div {
                        onresize: move |event| cell.measure(event),
                        class: "group/canvas bg-foreground/[0.03] relative min-h-0 flex-1 overflow-hidden rounded-xl",
                        // Keyed on the round: each one draws the canvas anew.
                        for current_round in [round()] {
                            Canvas {
                                key: "{current_round}",
                                is_laid_out,
                                label: canvas_label.clone(),
                                subject: "the pipeline",
                                hint_id: hint_id.clone(),
                                layout: layout.clone(),
                                orientation,
                                state: state.clone(),
                                running_id: phase_id,
                                is_demonstrating: is_autoplaying,
                                pressed,
                                on_action: move |action: GraphAction| session.act(action),
                                on_run: move |_| session.act(GraphAction::Ran),
                            }
                        }
                        p { id: "{hint_id}", class: "sr-only", "{CANVAS_HINT}" }
                    }

                    Legend {}
                }
                LiveRegion { message }
            }
        }
    }
}
