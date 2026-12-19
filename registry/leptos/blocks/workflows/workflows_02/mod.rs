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

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::PlayIcon;
use ndekoui_leptos::use_id;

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

fn legend_entry_of(port_type: PortType) -> impl IntoView + use<> {
    let color = type_color_of(port_type);
    let line_style = format!("background-color:{color}");
    view! {
        <li class="flex items-center gap-1.5">
            <span aria-hidden="true" style=line_style class="h-0.5 w-4 rounded-full"></span>
            {type_word_of(port_type)}
        </li>
    }
}

#[component]
fn Legend() -> impl IntoView {
    let entries = PORT_TYPES.into_iter().map(legend_entry_of);
    let entries = entries.collect_view();
    view! {
        <ul
            aria-label="What each wire carries"
            class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-xs"
        >
            {entries}
        </ul>
    }
}

/// A pipeline editor that answers help-center questions: five nodes wired on a canvas that pans
/// and zooms. A wire is drawn from a port to the next node, or picked from the menu of an input,
/// and only joins ports of the same type. A run follows the wires, serves from cache what did not
/// change, and the demonstration shows a refused wire, a new one, a failed node and its retry.
#[component]
pub fn Workflows02() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let (cell, is_phone) = use_is_phone();
    let is_visible = use_document_visible();
    let is_on_screen = Signal::derive(move || is_in_view.get() && is_visible.get());
    let hint_id = use_id();
    let round = RwSignal::new(0_u32);
    let orientation = Memo::new(move |_| orientation_of(is_phone.get()));
    let wires = Memo::new(move |_| state.with(|state| state.wires.clone()));
    let layout = Memo::new(move |_| {
        let current = orientation.get();
        wires.with(|wires| layout_of(wires, current))
    });
    let phase = Memo::new(move |_| state.with(phase_of));
    let phase_id = Memo::new(move |_| phase.get().map(|phase| phase.id));
    let refused_id =
        Memo::new(move |_| state.with(|state| state.refused.as_ref().map(|refused| refused.id)));
    let run_line = Signal::derive(move || {
        let running_id = phase_id.get();
        state.with(|state| run_line_of(state, running_id))
    });
    let run_state = Signal::derive(move || morph_of(phase.get().is_some()));
    let run_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("run");
        pressed_solid_of(is_pressed).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let notice = state.with(|state| state.notice.clone());
        spoken_unless(is_autoplaying.get(), &notice).to_string()
    });
    let is_laid_out = Signal::derive(move || is_phone.get().is_some());

    // A run holds its place off screen and in a hidden tab, as the session does: the node it is on
    // starts over on return.
    Effect::new(move |_| {
        let Some(current) = phase.get() else {
            return;
        };
        if !is_on_screen.get() {
            return;
        }
        let token = current.token;
        let end = move || act.run(GraphAction::PhaseEnded { token });
        let timer = start_timeout(end, current.ms);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        let Some(id) = refused_id.get() else {
            return;
        };
        if !is_on_screen.get() {
            return;
        }
        let clear = move || act.run(GraphAction::RefusalCleared { id });
        let timer = start_timeout(clear, REFUSAL_MS);
        on_cleanup(move || timer.clear());
    });

    let run = Callback::new(move |_: ()| act.run(GraphAction::Ran));
    // A new round starts on a fresh canvas, so the view a person left does not hide the
    // demonstration.
    let replay = Callback::new(move |_: ()| {
        restart.run(());
        round.update(|current| *current += 1);
    });
    let canvas_hint_id = hint_id.clone();
    // Keyed on the round: each one draws the canvas anew.
    let canvas = move || {
        round.track();
        view! {
            <Canvas
                is_laid_out=is_laid_out
                label=format!("Canvas of {PIPELINE_NAME}")
                subject="the pipeline"
                hint_id=canvas_hint_id.clone()
                layout=layout
                orientation=orientation
                state=state
                running_id=phase_id
                is_demonstrating=is_autoplaying
                pressed=pressed
                on_action=act
                on_run=run
            />
        }
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container flex h-dvh min-h-[38rem] w-full flex-col overflow-hidden"
            >
                <div class="mx-auto flex min-h-0 w-full max-w-7xl flex-1 flex-col gap-3 p-3 @3xl:gap-4 @3xl:p-4">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="truncate text-lg font-semibold">{PIPELINE_NAME}</h1>
                            <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs tabular-nums">
                                <Swap swap_key=run_line>{move || run_line.get()}</Swap>
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                        <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=replay
                                label="Replay the demo"
                            />
                            <MorphButton
                                r#type="button"
                                state=run_state
                                labels=run_labels()
                                idle_icon=|| view! { <PlayIcon /> }
                                on_click=move |_| run.run(())
                                class=run_class
                            />
                        </div>
                    </header>

                    <div
                        node_ref=cell.node()
                        class="group/canvas bg-foreground/[0.03] relative min-h-0 flex-1 overflow-hidden rounded-xl"
                    >
                        {canvas}
                        <p id=hint_id class="sr-only">
                            {CANVAS_HINT}
                        </p>
                    </div>

                    <Legend />
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
