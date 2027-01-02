pub mod auth_frame;
pub mod data;
pub mod session;
pub mod steps;

use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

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

fn focus_later(selector: &str) {
    focus_later_script(selector);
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

fn checked_target_of(is_in: bool) -> &'static str {
    if is_in {
        return HEADING;
    }
    FIRST_SLOT
}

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

pub struct Auth04 {
    key: Key,
}

component!(Auth04);
ndekoui_gpui::default_new!(Auth04);

#[allow(dead_code)]
impl Auth04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let marks = use_travel_group(window, cx);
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
        let after_of = {
            let session = session.clone();
            move |action: AuthAction| {
                let current = session.state();
                reducer(&current, &action)
            }
        };

        let act_and_land = {
            let session = session.clone();
            move |action: AuthAction| {
                session.act(action);
                focus_later(HEADING);
            }
        };

        let request_code = {
            let act_and_land = act_and_land.clone();
            let after_of = after_of.clone();
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let after = after_of(AuthAction::CodeRequested);
                session.act(AuthAction::CodeRequested);
                if !after.is_sending {
                    focus_later(EMAIL_FIELD);
                    return;
                }
                let sent = {
                    let act_and_land = act_and_land.clone();
                    move || act_and_land(AuthAction::CodeSent)
                };
                timeouts.schedule(sent, SEND_MS);
            }
        };

        let press_provider = {
            let act_and_land = act_and_land.clone();
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |id: ProviderId| {
                session.act(AuthAction::ProviderPressed { id });
                let returned = {
                    let act_and_land = act_and_land.clone();
                    move || act_and_land(AuthAction::ProviderReturned { id })
                };
                timeouts.schedule(returned, PROVIDER_MS);
            }
        };

        let submit_code = {
            let after_of = after_of.clone();
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let after = after_of(AuthAction::CodeSubmitted);
                session.act(AuthAction::CodeSubmitted);
                if !after.is_checking {
                    focus_later(FIRST_SLOT);
                    return;
                }
                let checked = reducer(&after, &AuthAction::CodeChecked);
                let is_in = checked.step == AuthStep::Workspace;
                let check = {
                    let session = session.clone();
                    move || {
                        session.act(AuthAction::CodeChecked);
                        let target = checked_target_of(is_in);
                        focus_later(target);
                    }
                };
                timeouts.schedule(check, CHECK_MS);
            }
        };

        let resend = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                session.act(AuthAction::ResendPressed);
                let faded = {
                    let session = session.clone();
                    move || session.act(AuthAction::ResendFaded)
                };
                timeouts.schedule(faded, RESENT_MS);
            }
        };

        let restart_sign_in = {
            let act_and_land = act_and_land.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                timeouts.clear_all();
                act_and_land(AuthAction::Restarted);
            }
        };

        let open_when_ready = {
            let act_and_land = act_and_land.clone();
            let timeouts = timeouts.clone();
            move || {
                let open = {
                    let act_and_land = act_and_land.clone();
                    move || act_and_land(AuthAction::Opened)
                };
                timeouts.schedule(open, OPEN_MS);
            }
        };

        let pick = {
            let act_and_land = act_and_land.clone();
            let open_when_ready = open_when_ready.clone();
            move |id: String| {
                act_and_land(AuthAction::WorkspacePicked { id });
                open_when_ready();
            }
        };

        let toggle_create = {
            let session = session.clone();
            move |_: ()| {
                let was_open = session.state().is_creating;
                session.act(AuthAction::CreateToggled);
                let target = toggled_target_of(was_open);
                focus_later(target);
            }
        };

        let create = {
            let session = session.clone();
            move |_: ()| {
                let after = after_of(AuthAction::CreateSubmitted);
                session.act(AuthAction::CreateSubmitted);
                let is_opening = after.step == AuthStep::Opening;
                if !is_opening {
                    focus_later(NEW_WORKSPACE);
                    return;
                }
                focus_later(HEADING);
                open_when_ready();
            }
        };

        let switch_workspace = move |_: ()| act_and_land(AuthAction::SwitchPressed);

        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };

        ClockGate::new().is_active(session.is_in_view()).child(
            AuthFrame::new()
                .probe(session.probe())
                .aside(
                    ReplayButton::new()
                        .is_shown(can_replay)
                        .on_replay(replay)
                        .label("Replay")
                        .into_any_element(),
                )
                .footer(FOOTER)
                .announcer(LiveRegion::new().message(message).into_any_element())
                .children(
                    StepSwap::new()
                        .step_key(step_key)
                        .content(move || {
                            Roots::new()
                                .when(is_start, |parent| {
                                    parent.child(
                                        StartStep::new(state.clone())
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_action({
                                                let session = session.clone();
                                                move |action: AuthAction| session.act(action)
                                            })
                                            .on_request(request_code.clone())
                                            .on_provider(press_provider.clone()),
                                    )
                                })
                                .when(is_code, |parent| {
                                    parent.child(
                                        CodeStep::new(state.clone())
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_action({
                                                let session = session.clone();
                                                move |action: AuthAction| session.act(action)
                                            })
                                            .on_submit(submit_code.clone())
                                            .on_resend(resend.clone())
                                            .on_restart(restart_sign_in.clone()),
                                    )
                                })
                                .when(is_workspace, |parent| {
                                    parent.child(
                                        WorkspaceStep::new(state.clone(), marks)
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_action({
                                                let session = session.clone();
                                                move |action: AuthAction| session.act(action)
                                            })
                                            .on_pick(pick.clone())
                                            .on_toggle_create(toggle_create.clone())
                                            .on_create(create.clone())
                                            .on_restart(restart_sign_in.clone()),
                                    )
                                })
                                .when_some(opening.clone(), |parent, workspace| {
                                    parent.child(OpeningStep::new(workspace, marks))
                                })
                                .when_some(entered.clone(), |parent, workspace| {
                                    parent.child(
                                        DoneStep::new(workspace, marks)
                                            .account(state.account.clone())
                                            .on_switch(switch_workspace.clone())
                                            .on_restart(restart_sign_in.clone()),
                                    )
                                })
                        })
                        .roots(window, cx),
                ),
        )
    }
}

pub(super) fn focus_later_script(selector: &str) {
    page::focus_on(selector);
}
