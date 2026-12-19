pub mod auth_frame;
pub mod data;
pub mod session;
pub mod steps;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::motion::{TravelGroup, use_travel_group};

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

fn key_of(step: AuthStep) -> &'static str {
    match step {
        AuthStep::Start => "start",
        AuthStep::Code => "code",
        AuthStep::Workspace => "workspace",
        AuthStep::Opening => "opening",
        AuthStep::Done => "done",
    }
}

/// A step that leaves stays in the page while it fades, ahead of the one that arrives: the last
/// match is the one on screen.
fn focus_last_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(matches) = root.query_selector_all(selector) else {
        return;
    };
    let count = matches.length();
    if count == 0 {
        return;
    }
    let last_index = count - 1;
    let Some(target) = matches.item(last_index) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses what `selector` finds in the block once the page has drawn it.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_last_in(root, selector));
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

fn opening_view_of(state: Signal<AuthState>, marks: TravelGroup) -> AnyView {
    let opening = state.with_untracked(|state| picked_at(state, AuthStep::Opening));
    let Some(workspace) = opening else {
        return ().into_any();
    };
    view! { <OpeningStep workspace=workspace marks=marks /> }.into_any()
}

fn done_view_of(
    state: Signal<AuthState>,
    marks: TravelGroup,
    on_switch: Callback<()>,
    on_restart: Callback<()>,
) -> AnyView {
    let entered = state.with_untracked(|state| picked_at(state, AuthStep::Done));
    let Some(workspace) = entered else {
        return ().into_any();
    };
    let account = state.with_untracked(|state| state.account.clone());
    view! {
        <DoneStep
            workspace=workspace
            account=account
            marks=marks
            on_switch=on_switch
            on_restart=on_restart
        />
    }
    .into_any()
}

/// Sign in without a password: a provider the person already has, or a code by email, then the
/// workspace to open, or a new one.
#[component]
pub fn Auth04() -> impl IntoView {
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
    let marks = use_travel_group();
    let step = Memo::new(move |_| state.with(|state| state.step));
    let step_key = Signal::derive(move || key_of(step.get()));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let is_demonstrating = is_autoplaying.get();
        spoken_unless(is_demonstrating, &spoken).to_string()
    });
    let can_replay = Signal::derive(move || {
        let finished = is_finished.get();
        let autoplaying = is_autoplaying.get();
        finished && !autoplaying
    });
    let after_of = move |action: AuthAction| state.with_untracked(|state| reducer(state, &action));

    // A person who moves to a new step lands on its title.
    let act_and_land = move |action: AuthAction| {
        act.run(action);
        focus_later(root, HEADING);
    };

    let request_code = Callback::new(move |()| {
        let after = after_of(AuthAction::CodeRequested);
        act.run(AuthAction::CodeRequested);
        if !after.is_sending {
            focus_later(root, EMAIL_FIELD);
            return;
        }
        let sent = move || act_and_land(AuthAction::CodeSent);
        timeouts.schedule(sent, SEND_MS);
    });

    let press_provider = Callback::new(move |id: ProviderId| {
        act.run(AuthAction::ProviderPressed { id });
        let returned = move || act_and_land(AuthAction::ProviderReturned { id });
        timeouts.schedule(returned, PROVIDER_MS);
    });

    // The code is read only while it is checked, so the outcome is known when it is sent.
    let submit_code = Callback::new(move |()| {
        let after = after_of(AuthAction::CodeSubmitted);
        act.run(AuthAction::CodeSubmitted);
        if !after.is_checking {
            focus_later(root, FIRST_SLOT);
            return;
        }
        let checked = reducer(&after, &AuthAction::CodeChecked);
        let is_in = checked.step == AuthStep::Workspace;
        let check = move || {
            act.run(AuthAction::CodeChecked);
            let target = checked_target_of(is_in);
            focus_later(root, target);
        };
        timeouts.schedule(check, CHECK_MS);
    });

    let resend = Callback::new(move |()| {
        act.run(AuthAction::ResendPressed);
        let faded = move || act.run(AuthAction::ResendFaded);
        timeouts.schedule(faded, RESENT_MS);
    });

    let restart_sign_in = Callback::new(move |()| {
        timeouts.clear_all();
        act_and_land(AuthAction::Restarted);
    });

    let open_when_ready = move || {
        let open = move || act_and_land(AuthAction::Opened);
        timeouts.schedule(open, OPEN_MS);
    };

    let pick = Callback::new(move |id: String| {
        act_and_land(AuthAction::WorkspacePicked { id });
        open_when_ready();
    });

    let toggle_create = Callback::new(move |()| {
        let was_open = state.with_untracked(|state| state.is_creating);
        act.run(AuthAction::CreateToggled);
        let target = toggled_target_of(was_open);
        focus_later(root, target);
    });

    let create = Callback::new(move |()| {
        let after = after_of(AuthAction::CreateSubmitted);
        act.run(AuthAction::CreateSubmitted);
        let is_opening = after.step == AuthStep::Opening;
        if !is_opening {
            focus_later(root, NEW_WORKSPACE);
            return;
        }
        focus_later(root, HEADING);
        open_when_ready();
    });

    let switch_workspace = Callback::new(move |()| act_and_land(AuthAction::SwitchPressed));

    // A step on its way belongs to the round it was asked for in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });

    let shown_step = move || match step.get() {
        AuthStep::Start => view! {
            <StartStep
                state=state
                pressed=pressed
                on_action=act
                on_request=request_code
                on_provider=press_provider
            />
        }
        .into_any(),
        AuthStep::Code => view! {
            <CodeStep
                state=state
                pressed=pressed
                on_action=act
                on_submit=submit_code
                on_resend=resend
                on_restart=restart_sign_in
            />
        }
        .into_any(),
        AuthStep::Workspace => view! {
            <WorkspaceStep
                state=state
                pressed=pressed
                marks=marks
                on_action=act
                on_pick=pick
                on_toggle_create=toggle_create
                on_create=create
                on_restart=restart_sign_in
            />
        }
        .into_any(),
        AuthStep::Opening => opening_view_of(state, marks),
        AuthStep::Done => done_view_of(state, marks, switch_workspace, restart_sign_in),
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <AuthFrame
                node_ref=root
                aside=move || view! { <ReplayButton is_shown=can_replay on_replay=replay label="Replay" /> }
                footer=FOOTER
                announcer=move || view! { <LiveRegion message=message /> }
            >
                <StepSwap step_key=step_key>{shown_step}</StepSwap>
            </AuthFrame>
        </ClockGate>
    }
}
