pub mod canvas;
pub mod data;
pub mod graph;
pub mod inspector;
pub mod layout;
pub mod session;
pub mod side_panel;
pub mod step_card;
pub mod step_tile;
pub mod use_pan_zoom;
pub mod use_width_band;
pub mod wires;
pub mod zoom_control;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, TriangleAlertIcon, UndoIcon, XIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::canvas::Canvas;
use self::data::{Step, WORKFLOW_NAME, shown_name_of};
use self::graph::{problems_of, problems_of_step, step_of};
use self::inspector::Inspector;
use self::layout::{Orientation, layout_of};
use self::session::{BuilderAction, PUBLISH_MS, PublishState, graph_of, session};
use self::side_panel::{BottomSheet, DEFAULT_WIDTH, ResizeHandle, SHEET_SHARE, is_own_escape};
use self::use_width_band::{WidthBand, use_width_band};

const CANVAS_HINT: &str = "Tab moves through the steps. The arrow keys follow the connections. Enter opens a step in the inspector. Alt with an arrow key moves the step along the grid. Delete removes it, and Undo brings it back. The menu of a step connects it without dragging.";

const INSPECTOR_LABEL: &str = "Step inspector";

const ASIDE: &str = "bg-card hairline-ring ring-border flex w-(--inspector) max-w-[46%] shrink-0 flex-col rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-200 starting:opacity-0";

const UNDO_BAR: &str = "surface-raised pointer-events-auto flex h-9 max-w-full items-center gap-1 rounded-full ps-3.5 pe-1 text-[13px]";

/// What the status beside Publish says.
const PROBLEMS: &str = "problems";

const READY: &str = "ready";

const LIVE: &str = "live";

/// Moves the focus once the page has drawn what the last action changed.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// After a refusal the focus goes to the field to fill, or to the inspector when a wire is missing.
const FOCUS_PROBLEM_LATER: &str = r#"
const mark = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const field = root?.querySelector('[aria-invalid="true"]');
  const heading = root?.querySelector("[data-inspector-heading]");
  const target = field ?? heading;
  target?.focus();
});
"#;

fn publish_labels() -> MorphLabels {
    MorphLabels::new("Publish", "Publishing", "Published")
}

fn morph_of(publish: PublishState) -> MorphState {
    match publish {
        PublishState::Draft => MorphState::Idle,
        PublishState::Publishing => MorphState::Busy,
        PublishState::Live => MorphState::Done,
    }
}

fn orientation_of(band: Option<WidthBand>) -> Orientation {
    let is_wide = band == Some(WidthBand::Wide);
    let is_unknown = band.is_none();
    if is_wide || is_unknown {
        return Orientation::Across;
    }
    Orientation::Down
}

fn steps_word_of(count: usize) -> String {
    if count == 1 {
        return "1 step".to_string();
    }
    format!("{count} steps")
}

fn wires_word_of(count: usize) -> String {
    if count == 1 {
        return "1 connection".to_string();
    }
    format!("{count} connections")
}

fn problem_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "problem";
    }
    "problems"
}

fn status_of(problem_count: usize, is_live: bool) -> &'static str {
    if problem_count > 0 {
        return PROBLEMS;
    }
    if is_live {
        return LIVE;
    }
    READY
}

fn stage_word_of(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Draft"
}

fn stage_variant_of(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn covered_of(is_sheet_open: bool) -> f64 {
    if is_sheet_open {
        return SHEET_SHARE;
    }
    0.0
}

fn shown_step_of(step: Option<&Step>, is_open: bool) -> Option<Step> {
    if is_open {
        return step.cloned();
    }
    None
}

fn step_button_of(id: &str) -> String {
    format!("[data-step-button=\"{id}\"]")
}

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn focus_problem_later(mark: Option<String>) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_PROBLEM_LATER);
    let _ = script.send(mark);
}

/// How many problems keep the workflow from going live, or that it is ready to.
#[component]
fn ProblemStatus(count: usize, is_live: bool) -> Element {
    let status = status_of(count, is_live);
    let word = problem_word_of(count);
    let has_problems = status == PROBLEMS;
    let is_ready = status == READY;
    rsx! {
        p { class: "flex h-8 items-center text-xs",
            Swap { swap_key: status,
                if has_problems {
                    span { class: "text-warning-foreground flex items-center gap-1.5 tabular-nums",
                        TriangleAlertIcon { class: "size-3.5" }
                        MotionNumber { value: count as f64 }
                        "{word}"
                    }
                }
                if is_ready {
                    span { class: "text-success-foreground flex items-center gap-1.5",
                        CircleCheckIcon { class: "size-3.5" }
                        "Ready to publish"
                    }
                }
            }
        }
    }
}

/// It stays until it is used or dismissed: a timer would take the focus away with it. The last
/// removed step stays shown while the line leaves.
#[component]
fn UndoLine(
    step: Option<Step>,
    on_undo: EventHandler<()>,
    on_dismiss: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let is_shown = step.is_some();
    let presence = use_presence(is_shown, motion);
    let mut kept = use_hook(|| CopyValue::new(step.clone()));
    if is_shown {
        kept.set(step.clone());
    }
    let Some(shown) = kept.cloned() else {
        return rsx! {};
    };
    let name = shown_name_of(&shown);
    rsx! {
        if presence.is_mounted() {
            div {
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                class: "pointer-events-none absolute inset-x-3 top-3 flex justify-center",
                div { class: UNDO_BAR,
                    span { class: "min-w-0 truncate", "{name} removed" }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        "data-undo": "true",
                        onclick: move |_| on_undo.call(()),
                        class: "text-primary-ink rounded-full",
                        UndoIcon {}
                        "Undo"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Dismiss",
                        onclick: move |_| on_dismiss.call(()),
                        class: "text-muted-foreground rounded-full",
                        XIcon {}
                    }
                }
            }
        }
    }
}

/// It lies over the canvas without taking its presses, so the zoom control under it still works.
#[component]
fn EmptyCanvas(on_restore: EventHandler<()>) -> Element {
    rsx! {
        div { class: "pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-3 p-6 text-center",
            p { class: "text-muted-foreground text-[13px]", "No step is left on the canvas" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_restore.call(()),
                class: "pointer-events-auto",
                "Restore the sample workflow"
            }
        }
    }
}

/// A workflow builder: five steps on a canvas that pans and zooms, wired from the port of one step
/// to the next. A step moves along the grid, opens in an inspector beside the canvas or in a sheet
/// over it on a phone, and is removed with an undo. The flow is checked as it changes, and Publish
/// points at what is missing. The demonstration connects a step, fills it in and publishes.
#[component]
pub fn Workflows01() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let (row, band) = use_width_band();
    let heading_id = use_id();
    let hint_id = use_id();
    let inspector_id = use_id();
    let mut inspector_width = use_signal(|| DEFAULT_WIDTH);
    let mut round = use_signal(|| 0_u32);
    let state = session.state();
    let current_band = band();
    let orientation = orientation_of(current_band);
    let is_laid_out = current_band.is_some();
    let layout = layout_of(&state.steps, &state.wires, orientation);
    let graph = graph_of(&state);
    let problems = problems_of(&graph);
    let problem_count = problems.len();
    let selected = step_of(&state.steps, state.selected_id);
    let shown_step = shown_step_of(selected, state.is_inspector_open);
    let is_sheet = current_band == Some(WidthBand::Phone);
    let is_compact = current_band == Some(WidthBand::Compact);
    let is_wide = current_band == Some(WidthBand::Wide);
    let is_panel = is_compact || is_wide;
    let has_shown_step = shown_step.is_some();
    let is_sheet_open = is_sheet && has_shown_step;
    let is_live = state.publish == PublishState::Live;
    let is_empty = state.steps.is_empty();
    let stage_word = stage_word_of(is_live);
    let is_autoplaying = session.is_autoplaying();
    let can_replay = session.is_finished() && !is_autoplaying;
    let message = spoken_unless(is_autoplaying, &state.notice).to_string();
    let steps_word = steps_word_of(state.steps.len());
    let wires_word = wires_word_of(state.wires.len());
    let width = inspector_width();
    let row_style = format!("--inspector:{width}px");
    let pressed = session.pressed();
    let is_publish_pressed = pressed == Some("publish");
    let publish_class = pressed_solid_of(is_publish_pressed);
    let canvas_label = format!("Canvas of {WORKFLOW_NAME}");
    let removed = state.removed.as_ref();
    let removed_step = removed.map(|entry| entry.step.clone());

    let act = use_callback(move |action: BuilderAction| session.act(action));
    let open = use_callback(move |(id, is_from_keyboard): (&'static str, bool)| {
        session.act(BuilderAction::Opened { id });
        if is_from_keyboard {
            focus_later(session.mark(), "[data-inspector-heading]");
        }
    });
    let close = use_callback(move |_: ()| {
        let selected_id = session.state().selected_id;
        session.act(BuilderAction::Closed);
        let Some(id) = selected_id else {
            return;
        };
        let selector = step_button_of(id);
        focus_later(session.mark(), &selector);
    });
    let remove = use_callback(move |id: &'static str| {
        session.act(BuilderAction::Removed { id });
        focus_later(session.mark(), "[data-undo]");
    });
    let undo = use_callback(move |_: ()| {
        let lost = session.state().removed;
        session.act(BuilderAction::Undone);
        let Some(lost) = lost else {
            return;
        };
        let selector = step_button_of(lost.step.id);
        focus_later(session.mark(), &selector);
    });
    let dismiss_undo = use_callback(move |_: ()| {
        session.act(BuilderAction::UndoDismissed);
        focus_later(session.mark(), "[data-canvas-frame]");
    });
    let publish = move |_: MouseEvent| {
        let current = session.state();
        let current_graph = graph_of(&current);
        let current_problems = problems_of(&current_graph);
        session.act(BuilderAction::PublishStarted);
        if !current_problems.is_empty() {
            focus_problem_later(session.mark());
            return;
        }
        if current.publish != PublishState::Draft {
            return;
        }
        let done = move || session.act(BuilderAction::PublishDone);
        timeouts.schedule(done, PUBLISH_MS);
    };
    let close_on_escape = move |event: KeyboardEvent| {
        if is_own_escape(&event) {
            close.call(());
        }
    };
    let inspector_for = |step: Step| {
        let step_problems = problems_of_step(&problems, step.id);
        rsx! {
            Inspector {
                step,
                graph: graph.clone(),
                problems: step_problems,
                heading_id: heading_id.clone(),
                on_action: act,
                on_remove: remove,
                on_close: close,
            }
        }
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container flex h-dvh min-h-[38rem] w-full flex-col overflow-hidden",
                div { class: "mx-auto flex min-h-0 w-full max-w-7xl flex-1 flex-col gap-3 p-3 @3xl:gap-4 @3xl:p-4",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            div { class: "flex items-center gap-2",
                                h1 { class: "truncate text-lg font-semibold", "{WORKFLOW_NAME}" }
                                Badge { variant: stage_variant_of(is_live),
                                    Swap { swap_key: stage_word, "{stage_word}" }
                                }
                            }
                            p { class: "text-muted-foreground text-xs tabular-nums",
                                "{steps_word} · {wires_word}"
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
                            ProblemStatus { count: problem_count, is_live }
                            MorphButton {
                                r#type: "button",
                                state: morph_of(state.publish),
                                labels: publish_labels(),
                                onclick: publish,
                                class: publish_class,
                            }
                        }
                    }

                    div {
                        onresize: move |event| row.measure(event),
                        style: "{row_style}",
                        class: "flex min-h-0 flex-1",
                        div { class: "group/canvas bg-foreground/[0.03] relative min-w-0 flex-1 overflow-hidden rounded-xl",
                            // Keyed on the round: each one draws the canvas anew.
                            for current_round in [round()] {
                                Canvas {
                                    key: "{current_round}",
                                    is_laid_out,
                                    label: canvas_label.clone(),
                                    subject: "the workflow",
                                    hint_id: hint_id.clone(),
                                    inspector_id: inspector_id.clone(),
                                    graph: graph.clone(),
                                    problems: problems.clone(),
                                    layout: layout.clone(),
                                    orientation,
                                    selected_id: state.selected_id,
                                    is_inspector_open: state.is_inspector_open,
                                    covered: covered_of(is_sheet_open),
                                    wiring: state.wiring,
                                    is_demonstrating: is_autoplaying,
                                    pressed,
                                    on_action: act,
                                    on_open: open,
                                    on_remove: remove,
                                }
                            }
                            p { id: "{hint_id}", class: "sr-only", "{CANVAS_HINT}" }
                            if is_empty {
                                EmptyCanvas { on_restore: move |_| session.act(BuilderAction::Restored) }
                            }
                            UndoLine {
                                step: removed_step,
                                on_undo: undo,
                                on_dismiss: dismiss_undo,
                            }
                            if is_sheet {
                                BottomSheet {
                                    id: inspector_id.clone(),
                                    is_open: is_sheet_open,
                                    label: INSPECTOR_LABEL,
                                    on_close: close,
                                    if let Some(step) = shown_step.clone() {
                                        {inspector_for(step)}
                                    }
                                }
                            }
                        }
                        if is_panel {
                            if let Some(step) = shown_step.clone() {
                                ResizeHandle {
                                    width,
                                    on_width_change: move |next: f64| inspector_width.set(next),
                                }
                                aside {
                                    id: inspector_id.clone(),
                                    aria_label: INSPECTOR_LABEL,
                                    onkeydown: close_on_escape,
                                    class: ASIDE,
                                    {inspector_for(step)}
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
