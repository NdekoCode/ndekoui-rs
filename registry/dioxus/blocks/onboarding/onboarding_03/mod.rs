pub mod data;
pub mod first_run;
pub mod invites;
pub mod phase_forms;
pub mod phase_row;
pub mod run;
pub mod session;
pub mod use_run_clock;

use dioxus::prelude::*;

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
    ModelId, PHASES, PhaseId, ToolId, WORKSPACE_NAME, index_of_phase, model_of, tool_of,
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

/// Where the focus script takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the focus script takes its selector.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Puts the focus on the element the selector finds in the block, on the
/// next frame, once the page shows it. A script moves the focus, since
/// Dioxus desktop and mobile run Rust outside the webview.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
  root?.querySelector(__SELECTOR__)?.focus();
});
"#;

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

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let with_mark = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let script = with_mark.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&script);
}

/// What the current step asks for: the form of its step, or its first run.
/// A body keeps the state it last had while its step was current, so the
/// body that leaves shows what it showed, as React keeps a leaving element.
#[component]
fn PhaseBody(
    phase: PhaseId,
    state: WorkspaceState,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ToolId>,
    on_disconnect: EventHandler<ToolId>,
    on_type: EventHandler<(TextField, String)>,
    on_commit: EventHandler<()>,
    on_remove: EventHandler<String>,
    on_pick_model: EventHandler<ModelId>,
    on_continue: EventHandler<()>,
    on_run_again: EventHandler<()>,
) -> Element {
    let mut kept = use_hook(|| CopyValue::new(state.clone()));
    let is_current = state.phase == phase;
    if is_current {
        kept.set(state);
    }
    let held = kept.cloned();
    if phase == "watch" {
        let Some(run) = held.run else {
            return rsx! {};
        };
        return rsx! {
            FirstRun {
                run,
                agent_name: held.agent_name,
                model: held.model,
                on_run_again,
            }
        };
    }
    let is_continue_pressed = pressed == Some("continue");
    let continue_class = pressed_solid_of(is_continue_pressed);
    let continue_label = continue_label_of(phase);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_continue.call(());
    };
    let step = match phase {
        "tools" => rsx! {
            ToolsStep {
                state: held,
                pressed,
                on_connect,
                on_disconnect,
            }
        },
        "team" => rsx! {
            TeamStep {
                state: held,
                pressed,
                on_type,
                on_commit,
                on_remove,
            }
        },
        _ => rsx! {
            AgentStep { state: held, on_type, on_pick_model }
        },
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-4",
            {step}
            div { class: "flex justify-end",
                Button { r#type: "submit", class: continue_class, "{continue_label}" }
            }
        }
    }
}

/// A first-day setup that ends on real work: connect a tool, invite the
/// team, create an agent, then watch its first job run with the tools that
/// were connected. Each step folds into a line once it is done, with Edit
/// to go back to it.
#[component]
pub fn Onboarding03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let run = use_memo(move || session.state().run);
    let is_in_view = use_memo(move || session.is_in_view());
    use_run_clock(run, is_in_view, move || {
        session.act(WorkspaceAction::RunTicked);
    });
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let current_index = index_of_phase(state.phase);
    let is_last_step_over = is_last_step_over_of(&state);
    let done_count = done_count_of(current_index, is_last_step_over);
    let done_count_value = done_count as f64;
    let has_moved = state.moves > 0;
    let spoken = spoken_unless(is_autoplaying, &state.spoken);
    let message = spoken.to_string();
    let can_replay = session.is_finished() && !is_autoplaying;

    // Works out where an action leads before it is sent: a step that changes
    // takes the focus to its heading, an entry that is refused takes it to
    // what has to change.
    let act_and_follow = move |action: WorkspaceAction| {
        let before = session.state();
        let after = reducer(&before, &action);
        session.act(action);
        if after.phase != before.phase {
            focus_later(session.mark(), "[data-phase-heading]");
            return;
        }
        let was_refused = after.attempts != before.attempts;
        let Some(refusal) = after.hint else {
            return;
        };
        if was_refused {
            let field = refusal.field.as_str();
            let selector = format!("[data-field=\"{field}\"]");
            focus_later(session.mark(), &selector);
        }
    };
    // The tool answers on its own a moment after the press, whoever pressed.
    let connect = move |tool: ToolId| {
        session.act(WorkspaceAction::ConnectPressed(tool));
        timeouts.schedule(
            move || session.act(WorkspaceAction::Connected(tool)),
            CONNECT_MS,
        );
    };
    // The button that disconnects leaves with the connection, so the focus
    // goes back to Connect.
    let disconnect = move |tool: ToolId| {
        session.act(WorkspaceAction::Disconnected(tool));
        let selector = format!("[data-connect=\"{tool}\"]");
        focus_later(session.mark(), &selector);
    };
    let type_text = move |(field, value): (TextField, String)| {
        session.act(WorkspaceAction::Typed(field, value));
    };
    let commit_invites = move |_: ()| act_and_follow(WorkspaceAction::InviteCommitted);
    // The chip takes its button with it, so the focus goes back to the
    // address box.
    let remove_invite = move |address: String| {
        session.act(WorkspaceAction::InviteRemoved(address));
        focus_later(session.mark(), "[data-field=\"invites\"]");
    };
    let pick_model = move |model: ModelId| {
        session.act(WorkspaceAction::ModelPicked(model));
    };
    let continue_step = move |_: ()| act_and_follow(WorkspaceAction::Continued);
    let edit = move |phase: PhaseId| act_and_follow(WorkspaceAction::Edited(phase));
    // Run again leaves with the result it sat in, so the focus goes to the
    // heading of the step.
    let run_again = move |_: ()| {
        session.act(WorkspaceAction::RanAgain);
        focus_later(session.mark(), "[data-phase-heading]");
    };
    // A tool that is still connecting belongs to the round it was pressed
    // in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };
    let mut rows = Vec::new();
    for (index, phase) in PHASES.iter().enumerate() {
        let status = phase_status_of(index, current_index);
        let is_last = index == LAST_INDEX;
        let shows_ended_check = is_last && is_last_step_over;
        let marker = marker_of(status, shows_ended_check);
        let summary = summary_of(phase.id, &state);
        let number = index + 1;
        let body = rsx! {
            PhaseBody {
                phase: phase.id,
                state: state.clone(),
                pressed,
                on_connect: connect,
                on_disconnect: disconnect,
                on_type: type_text,
                on_commit: commit_invites,
                on_remove: remove_invite,
                on_pick_model: pick_model,
                on_continue: continue_step,
                on_run_again: run_again,
            }
        };
        rows.push(rsx! {
            PhaseRow {
                key: "{phase.id}",
                phase,
                number,
                status,
                marker,
                summary,
                has_moved,
                on_edit: edit,
                body,
            }
        });
    }

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container flex min-h-dvh w-full flex-col items-center p-4 @2xl:p-8",
                div { class: "flex w-full max-w-xl flex-col gap-5 @2xl:pt-4",
                    header { class: "flex items-center gap-3",
                        CompanyMark { seed: WORKSPACE_NAME, size: CompanyMarkSize::Lg }
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "truncate text-lg font-semibold", "Set up {WORKSPACE_NAME}" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                                span { class: "flex items-baseline gap-1 tabular-nums",
                                    MotionNumber { value: done_count_value }
                                    "of {TOTAL} steps done"
                                }
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: replay,
                            label: "Replay",
                        }
                    }

                    section {
                        "aria-label": "Workspace setup",
                        class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container rounded-xl px-4 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @md:px-5",
                        ol {
                            "aria-label": "Setup steps",
                            class: "flex flex-col",
                            {rows.into_iter()}
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
