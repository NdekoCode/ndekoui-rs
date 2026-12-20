pub mod data;
pub mod first_run;
pub mod invites;
pub mod phase_forms;
pub mod phase_row;
pub mod run;
pub mod session;
pub mod use_run_clock;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use leptos::web_sys::HtmlElement;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{
    ModelId, PHASES, Phase, PhaseId, ToolId, WORKSPACE_NAME, index_of_phase, model_of, tool_of,
};
use self::first_run::FirstRun;
use self::phase_forms::{AgentStep, TeamStep, ToolsStep};
use self::phase_row::{PhaseRow, PhaseStatus};
use self::run::{Run, is_run_done};
use self::session::{
    CONNECT_MS, LOOP_AFTER_MS, TOTAL, TextField, WorkspaceAction, WorkspaceState,
    connected_tools_of, initial, reducer, resting, script,
};
use self::use_run_clock::use_run_clock;

const LAST_INDEX: usize = PHASES.len() - 1;

fn phase_status_of(index: usize, current_index: usize) -> PhaseStatus {
    if index < current_index {
        return PhaseStatus::Done;
    }
    if index == current_index {
        return PhaseStatus::Current;
    }
    PhaseStatus::Upcoming
}

fn has_run_ended(run: &Option<Run>) -> bool {
    let Some(run) = run else {
        return false;
    };
    is_run_done(run)
}

fn marker_of(status: PhaseStatus, is_over: bool) -> PhaseStatus {
    if is_over {
        return PhaseStatus::Done;
    }
    status
}

fn done_count_of(current_index: usize, is_last_step_over: bool) -> usize {
    if is_last_step_over {
        return current_index + 1;
    }
    current_index
}

fn continue_label_of(phase: PhaseId) -> &'static str {
    if phase == "agent" {
        return "Create agent";
    }
    "Continue"
}

/// Linear, Linear and GitHub, Notion, Linear and GitHub.
fn list_of(names: &[&str]) -> String {
    let Some((last, head)) = names.split_last() else {
        return String::new();
    };
    if head.is_empty() {
        return last.to_string();
    }
    let joined = head.join(", ");
    format!("{joined} and {last}")
}

fn people_line_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 person invited");
    }
    format!("{count} people invited")
}

fn tool_name_of(id: ToolId) -> &'static str {
    let tool = tool_of(id);
    tool.name
}

fn summary_of(phase: PhaseId, state: &WorkspaceState) -> String {
    match phase {
        "tools" => {
            let connected = connected_tools_of(state);
            let names: Vec<&str> = connected.into_iter().map(tool_name_of).collect();
            let list = list_of(&names);
            format!("{list} connected")
        }
        "team" => people_line_of(state.invites.len()),
        "agent" => {
            let model = model_of(state.model).name;
            let name = state.agent_name.trim();
            format!("{name} on {model}")
        }
        _ => String::from("First job done"),
    }
}

/// Whether the last step is open on a run that is over.
fn is_last_step_over_of(state: &WorkspaceState) -> bool {
    let is_watching = state.phase == "watch";
    let is_run_over = has_run_ended(&state.run);
    is_watching && is_run_over
}

/// The state a body shows: the live one while its step is current, the
/// last one it had once its step is left, as React keeps a leaving element.
fn kept_state_of(
    current: &WorkspaceState,
    phase: PhaseId,
    previous: Option<&WorkspaceState>,
) -> WorkspaceState {
    let is_current = current.phase == phase;
    if is_current {
        return current.clone();
    }
    let Some(previous) = previous else {
        return current.clone();
    };
    previous.clone()
}

fn run_or_default(run: &Option<Run>) -> Run {
    let Some(run) = run else {
        return Run::default();
    };
    run.clone()
}

fn element_in(root: NodeRef<Div>, selector: &str) -> Option<web_sys::Element> {
    let root = root.get_untracked()?;
    root.query_selector(selector).ok().flatten()
}

fn focus_element(element: Option<web_sys::Element>) {
    let target = element.and_then(|element| element.dyn_into::<HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

/// Puts the focus on the element `selector` finds in the block, on the next
/// frame, once the page shows it.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || {
        let found = element_in(root, &selector);
        focus_element(found);
    });
}

/// What the current step asks for: the form of its step, or its first run.
/// A body keeps the state it last had while its step was current, so the
/// body that leaves shows what it showed.
#[component]
fn PhaseBody(
    phase: PhaseId,
    state: Signal<WorkspaceState>,
    pressed: Signal<Option<&'static str>>,
    on_connect: Callback<ToolId>,
    on_disconnect: Callback<ToolId>,
    on_type: Callback<(TextField, String)>,
    on_commit: Callback<()>,
    on_remove: Callback<String>,
    on_pick_model: Callback<ModelId>,
    on_continue: Callback<()>,
    on_run_again: Callback<()>,
) -> impl IntoView {
    let kept = Memo::new(move |previous: Option<&WorkspaceState>| {
        state.with(|current| kept_state_of(current, phase, previous))
    });
    let held: Signal<WorkspaceState> = Signal::from(kept);
    if phase == "watch" {
        let has_run = Memo::new(move |_| held.with(|state| state.run.is_some()));
        let run = Signal::derive(move || held.with(|state| run_or_default(&state.run)));
        let agent_name = Signal::derive(move || held.with(|state| state.agent_name.clone()));
        let model = Signal::derive(move || held.with(|state| state.model));
        let first_run = view! {
            <Show when=move || has_run.get()>
                <FirstRun
                    run=run
                    agent_name=agent_name
                    model=model
                    on_run_again=on_run_again
                />
            </Show>
        };
        return first_run.into_any();
    }
    let step = match phase {
        "tools" => view! {
            <ToolsStep
                state=held
                pressed=pressed
                on_connect=on_connect
                on_disconnect=on_disconnect
            />
        }
        .into_any(),
        "team" => view! {
            <TeamStep
                state=held
                pressed=pressed
                on_type=on_type
                on_commit=on_commit
                on_remove=on_remove
            />
        }
        .into_any(),
        _ => view! { <AgentStep state=held on_type=on_type on_pick_model=on_pick_model /> }
            .into_any(),
    };
    let continue_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("continue");
        let look = pressed_solid_of(is_pressed);
        look.to_string()
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_continue.run(());
    };
    view! {
        <form novalidate=true on:submit=submit class="flex flex-col gap-4">
            {step}
            <div class="flex justify-end">
                <Button r#type="submit" class=continue_class>
                    {continue_label_of(phase)}
                </Button>
            </div>
        </form>
    }
    .into_any()
}

/// A first-day setup that ends on real work: connect a tool, invite the
/// team, create an agent, then watch its first job run with the tools that
/// were connected. Each step folds into a line once it is done, with Edit
/// to go back to it.
#[component]
pub fn Onboarding03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let tick_run = Callback::new(move |_: ()| act.run(WorkspaceAction::RunTicked));
    let run = Signal::derive(move || state.with(|state| state.run.clone()));
    use_run_clock(run, session.is_in_view, tick_run);
    let current_index = Memo::new(move |_| state.with(|state| index_of_phase(state.phase)));
    let is_last_step_over = Memo::new(move |_| state.with(is_last_step_over_of));
    let done_count = Signal::derive(move || {
        let count = done_count_of(current_index.get(), is_last_step_over.get());
        count as f64
    });
    let has_moved = Signal::derive(move || state.with(|state| state.moves > 0));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let message = spoken_unless(is_autoplaying.get(), &spoken);
        message.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());

    // Works out where an action leads before it is sent: a step that changes
    // takes the focus to its heading, an entry that is refused takes it to
    // what has to change.
    let act_and_follow = Callback::new(move |action: WorkspaceAction| {
        let before = state.get_untracked();
        let after = reducer(&before, &action);
        act.run(action);
        if after.phase != before.phase {
            focus_later(root, String::from("[data-phase-heading]"));
            return;
        }
        let was_refused = after.attempts != before.attempts;
        let Some(refusal) = after.hint else {
            return;
        };
        if was_refused {
            let field = refusal.field.as_str();
            focus_later(root, format!("[data-field=\"{field}\"]"));
        }
    });
    // The tool answers on its own a moment after the press, whoever pressed.
    let connect = Callback::new(move |tool: ToolId| {
        act.run(WorkspaceAction::ConnectPressed(tool));
        timeouts.schedule(
            move || act.run(WorkspaceAction::Connected(tool)),
            CONNECT_MS,
        );
    });
    // The button that disconnects leaves with the connection, so the focus
    // goes back to Connect.
    let disconnect = Callback::new(move |tool: ToolId| {
        act.run(WorkspaceAction::Disconnected(tool));
        focus_later(root, format!("[data-connect=\"{tool}\"]"));
    });
    let type_text = Callback::new(move |(field, value): (TextField, String)| {
        act.run(WorkspaceAction::Typed(field, value));
    });
    let commit_invites = Callback::new(move |_: ()| {
        act_and_follow.run(WorkspaceAction::InviteCommitted);
    });
    // The chip takes its button with it, so the focus goes back to the
    // address box.
    let remove_invite = Callback::new(move |address: String| {
        act.run(WorkspaceAction::InviteRemoved(address));
        focus_later(root, String::from("[data-field=\"invites\"]"));
    });
    let pick_model = Callback::new(move |model: ModelId| {
        act.run(WorkspaceAction::ModelPicked(model));
    });
    let continue_step = Callback::new(move |_: ()| {
        act_and_follow.run(WorkspaceAction::Continued);
    });
    let edit = Callback::new(move |phase: PhaseId| {
        act_and_follow.run(WorkspaceAction::Edited(phase));
    });
    // Run again leaves with the result it sat in, so the focus goes to the
    // heading of the step.
    let run_again = Callback::new(move |_: ()| {
        act.run(WorkspaceAction::RanAgain);
        focus_later(root, String::from("[data-phase-heading]"));
    });
    // A tool that is still connecting belongs to the round it was pressed
    // in.
    let replay = Callback::new(move |_: ()| {
        timeouts.clear_all();
        restart.run(());
    });
    let phase_row = move |index: usize, phase: &'static Phase| {
        let is_last = index == LAST_INDEX;
        let number = index + 1;
        let status = Signal::derive(move || phase_status_of(index, current_index.get()));
        let marker = Signal::derive(move || {
            let shows_ended_check = is_last && is_last_step_over.get();
            marker_of(status.get(), shows_ended_check)
        });
        let summary = Signal::derive(move || state.with(|state| summary_of(phase.id, state)));
        let body = ViewFn::from(move || {
            view! {
                <PhaseBody
                    phase=phase.id
                    state=state
                    pressed=pressed
                    on_connect=connect
                    on_disconnect=disconnect
                    on_type=type_text
                    on_commit=commit_invites
                    on_remove=remove_invite
                    on_pick_model=pick_model
                    on_continue=continue_step
                    on_run_again=run_again
                />
            }
        });
        view! {
            <PhaseRow
                phase=phase
                number=number
                status=status
                marker=marker
                summary=summary
                has_moved=has_moved
                on_edit=edit
                body=body
            />
        }
    };
    let rows = move || {
        let mut items = Vec::new();
        for (index, phase) in PHASES.iter().enumerate() {
            items.push(phase_row(index, phase));
        }
        items
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container flex min-h-dvh w-full flex-col items-center p-4 @2xl:p-8"
            >
                <div class="flex w-full max-w-xl flex-col gap-5 @2xl:pt-4">
                    <header class="flex items-center gap-3">
                        <CompanyMark seed=WORKSPACE_NAME size=CompanyMarkSize::Lg />
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="truncate text-lg font-semibold">
                                "Set up " {WORKSPACE_NAME}
                            </h1>
                            <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                                <span class="flex items-baseline gap-1 tabular-nums">
                                    <MotionNumber value=done_count />
                                    "of " {TOTAL} " steps done"
                                </span>
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                        <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
                    </header>

                    <section
                        aria-label="Workspace setup"
                        class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container rounded-xl px-4 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @md:px-5"
                    >
                        <ol aria-label="Setup steps" class="flex flex-col">
                            {rows}
                        </ol>
                    </section>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}
