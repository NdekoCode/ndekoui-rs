pub mod auth_frame;
pub mod data;
pub mod session;
pub mod steps;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_travel_group;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::auth_frame::{AuthFrame, StepSwap};
use self::data::{ProviderId, Workspace};
use self::session::{
    AuthAction, AuthState, AuthStep, CHECK_MS, LOOP_AFTER_MS, OPEN_MS, PROVIDER_MS, RESENT_MS,
    SEND_MS, initial, picked_of, reducer, resting, script,
};
use self::steps::{CodeStep, DoneStep, OpeningStep, StartStep, WorkspaceStep};

const HEADING: &str = "[data-step-heading]";

const EMAIL_FIELD: &str = "[data-email]";

const FIRST_SLOT: &str = "[data-code-slot=\"0\"]";

const CREATE_WORKSPACE: &str = "[data-create-workspace]";

const NEW_WORKSPACE: &str = "[data-new-workspace]";

const FOOTER: &str = "Trouble signing in? A workspace admin can send you a new invitation.";

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it. A step that leaves
/// stays in the page while it fades, ahead of the one that arrives: the last match is the one on
/// screen. A script moves the focus, since Dioxus desktop and mobile run Rust outside the page.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const matches = document.querySelectorAll(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`);
  const target = matches.item(matches.length - 1);
  target?.focus();
});
"#;

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let source = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = source.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

fn key_of(step: AuthStep) -> &'static str {
    match step {
        AuthStep::Start => "start",
        AuthStep::Code => "code",
        AuthStep::Workspace => "workspace",
        AuthStep::Opening => "opening",
        AuthStep::Done => "done",
    }
}

/// Where a checked code sends the focus: the title of the next step, or the first slot again.
fn checked_target_of(is_in: bool) -> &'static str {
    if is_in {
        return HEADING;
    }
    FIRST_SLOT
}

/// Where the focus goes once the new workspace form opens or closes.
fn toggled_target_of(was_open: bool) -> &'static str {
    if was_open {
        return CREATE_WORKSPACE;
    }
    NEW_WORKSPACE
}

fn picked_at(state: &AuthState, step: AuthStep) -> Option<Workspace> {
    if state.step != step {
        return None;
    }
    picked_of(state).cloned()
}

/// Sign in without a password: a provider the person already has, or a code by email, then the
/// workspace to open, or a new one.
#[component]
pub fn Auth04() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let marks = use_travel_group();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let opening = picked_at(&state, AuthStep::Opening);
    let entered = picked_at(&state, AuthStep::Done);
    let step_key = key_of(state.step);
    let is_start = state.step == AuthStep::Start;
    let is_code = state.step == AuthStep::Code;
    let is_workspace = state.step == AuthStep::Workspace;
    let after_of = move |action: AuthAction| {
        let current = session.state();
        reducer(&current, &action)
    };

    // A person who moves to a new step lands on its title.
    let act_and_land = move |action: AuthAction| {
        session.act(action);
        let mark = session.mark();
        focus_later(mark, HEADING);
    };

    let request_code = move |_: ()| {
        let after = after_of(AuthAction::CodeRequested);
        session.act(AuthAction::CodeRequested);
        if !after.is_sending {
            let mark = session.mark();
            focus_later(mark, EMAIL_FIELD);
            return;
        }
        let sent = move || act_and_land(AuthAction::CodeSent);
        timeouts.schedule(sent, SEND_MS);
    };

    let press_provider = move |id: ProviderId| {
        session.act(AuthAction::ProviderPressed { id });
        let returned = move || act_and_land(AuthAction::ProviderReturned { id });
        timeouts.schedule(returned, PROVIDER_MS);
    };

    // The code is read only while it is checked, so the outcome is known when it is sent.
    let submit_code = move |_: ()| {
        let after = after_of(AuthAction::CodeSubmitted);
        session.act(AuthAction::CodeSubmitted);
        if !after.is_checking {
            let mark = session.mark();
            focus_later(mark, FIRST_SLOT);
            return;
        }
        let checked = reducer(&after, &AuthAction::CodeChecked);
        let is_in = checked.step == AuthStep::Workspace;
        let check = move || {
            session.act(AuthAction::CodeChecked);
            let target = checked_target_of(is_in);
            let mark = session.mark();
            focus_later(mark, target);
        };
        timeouts.schedule(check, CHECK_MS);
    };

    let resend = move |_: ()| {
        session.act(AuthAction::ResendPressed);
        let faded = move || session.act(AuthAction::ResendFaded);
        timeouts.schedule(faded, RESENT_MS);
    };

    let restart_sign_in = move |_: ()| {
        timeouts.clear_all();
        act_and_land(AuthAction::Restarted);
    };

    let open_when_ready = move || {
        let open = move || act_and_land(AuthAction::Opened);
        timeouts.schedule(open, OPEN_MS);
    };

    let pick = move |id: String| {
        act_and_land(AuthAction::WorkspacePicked { id });
        open_when_ready();
    };

    let toggle_create = move |_: ()| {
        let was_open = session.state().is_creating;
        session.act(AuthAction::CreateToggled);
        let target = toggled_target_of(was_open);
        let mark = session.mark();
        focus_later(mark, target);
    };

    let create = move |_: ()| {
        let after = after_of(AuthAction::CreateSubmitted);
        session.act(AuthAction::CreateSubmitted);
        let is_opening = after.step == AuthStep::Opening;
        if !is_opening {
            let mark = session.mark();
            focus_later(mark, NEW_WORKSPACE);
            return;
        }
        let mark = session.mark();
        focus_later(mark, HEADING);
        open_when_ready();
    };

    let switch_workspace = move |_: ()| act_and_land(AuthAction::SwitchPressed);

    // A step on its way belongs to the round it was asked for in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            AuthFrame {
                mark: session.mark(),
                on_mounted: move |event| session.on_mounted(event),
                aside: rsx! {
                    ReplayButton { is_shown: can_replay, on_replay: replay, label: "Replay" }
                },
                footer: FOOTER,
                announcer: rsx! {
                    LiveRegion { message }
                },
                StepSwap { step_key,
                    if is_start {
                        StartStep {
                            state: state.clone(),
                            pressed,
                            on_action: move |action: AuthAction| session.act(action),
                            on_request: request_code,
                            on_provider: press_provider,
                        }
                    }
                    if is_code {
                        CodeStep {
                            state: state.clone(),
                            pressed,
                            on_action: move |action: AuthAction| session.act(action),
                            on_submit: submit_code,
                            on_resend: resend,
                            on_restart: restart_sign_in,
                        }
                    }
                    if is_workspace {
                        WorkspaceStep {
                            state: state.clone(),
                            pressed,
                            marks,
                            on_action: move |action: AuthAction| session.act(action),
                            on_pick: pick,
                            on_toggle_create: toggle_create,
                            on_create: create,
                            on_restart: restart_sign_in,
                        }
                    }
                    if let Some(workspace) = opening {
                        OpeningStep { workspace, marks }
                    }
                    if let Some(workspace) = entered {
                        DoneStep {
                            workspace,
                            account: state.account.clone(),
                            marks,
                            on_switch: switch_workspace,
                            on_restart: restart_sign_in,
                        }
                    }
                }
            }
        }
    }
}
