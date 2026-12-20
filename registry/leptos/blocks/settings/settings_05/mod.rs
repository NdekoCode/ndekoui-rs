pub mod data;
pub mod devices;
pub mod session;
pub mod settings_frame;
pub mod sign_in_ways;
pub mod two_step;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{LinkStatus, ProviderId, SignedInDevice};
use self::devices::DeviceList;
use self::session::{
    CONNECT_MS, LOOP_AFTER_MS, SecurityAction, SecurityState, TwoStep, VERIFY_MS,
    connected_count_of, initial, other_count_of, reducer, resting, script,
};
use self::settings_frame::{SettingsFrame, SettingsSection};
use self::sign_in_ways::SignInWays;
use self::two_step::TwoStepCard;

const DEVICE_LIST: &str = "[data-devices]";

const SIGN_OUT_CANCEL: &str = "[data-sign-out-cancel]";

const SIGN_OUT_ALL: &str = "[data-sign-out-all]";

const TWO_STEP: &str = "[data-two-step]";

fn ways_line_of(state: &SecurityState) -> String {
    let count = connected_count_of(state);
    if count == 0 {
        return "No account signs you in: you sign in with a link sent by email".to_string();
    }
    if count > 1 {
        return format!("{count} accounts can sign you in");
    }
    let only = state
        .providers
        .iter()
        .find(|provider| provider.status == LinkStatus::Connected);
    let name = only.map_or("", |provider| provider.name);
    format!("Only {name} signs you in. Connect a second account so losing one never locks you out")
}

fn keep_of(id: ProviderId) -> String {
    format!("[data-keep=\"{}\"]", id.value())
}

fn provider_action_of(id: ProviderId) -> String {
    format!("[data-provider-action=\"{}\"]", id.value())
}

fn neighbour_of<'a>(others: &[&'a SignedInDevice], id: &str) -> Option<&'a SignedInDevice> {
    let Some(index) = others.iter().position(|device| device.id == id) else {
        return others.first().copied();
    };
    let after = others.get(index + 1);
    if let Some(after) = after {
        return Some(*after);
    }
    let before_index = index.checked_sub(1)?;
    others.get(before_index).copied()
}

/// A device signed out takes its button with it: the focus goes to the next device, or to the
/// list.
fn focus_after_sign_out_of(devices: &[SignedInDevice], id: &str) -> String {
    let others: Vec<&SignedInDevice> = devices
        .iter()
        .filter(|device| !device.is_this_device)
        .collect();
    let Some(neighbour) = neighbour_of(&others, id) else {
        return DEVICE_LIST.to_string();
    };
    format!("[data-sign-out=\"{}\"]", neighbour.id)
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// A security page: the accounts that sign the person in, the devices signed in, and two-step
/// verification. The last way in, every other device and two-step going off each ask before they
/// go; the demonstration walks through all three sections.
#[component]
pub fn Settings05() -> impl IntoView {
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
    let devices = Signal::derive(move || state.with(|state| state.devices.clone()));
    let other_count = Signal::derive(move || state.with(other_count_of));
    let is_confirming_all = Signal::derive(move || state.with(|state| state.is_confirming_all));
    let shows_sign_out_all = Signal::derive(move || {
        let has_others = other_count.get() > 0;
        let is_asking = is_confirming_all.get();
        has_others && !is_asking
    });
    let ways_line = Signal::derive(move || state.with(ways_line_of));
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
    let sign_out_all_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("sign-out-all");
        pressed_quiet_of(is_pressed).to_string()
    });
    let after_of =
        move |action: SecurityAction| state.with_untracked(|state| reducer(state, &action));

    let connect = Callback::new(move |id: ProviderId| {
        act.run(SecurityAction::ConnectStarted { id });
        timeouts.schedule(
            move || act.run(SecurityAction::Connected { id }),
            CONNECT_MS,
        );
    });

    let disconnect = Callback::new(move |id: ProviderId| {
        let after = after_of(SecurityAction::DisconnectAsked { id });
        act.run(SecurityAction::DisconnectAsked { id });
        if after.confirming_id == Some(id) {
            focus_later(root, keep_of(id));
        }
    });

    let confirm_disconnect = Callback::new(move |id: ProviderId| {
        act.run(SecurityAction::DisconnectConfirmed { id });
        focus_later(root, provider_action_of(id));
    });

    let keep = Callback::new(move |()| {
        let id = state.with_untracked(|state| state.confirming_id);
        act.run(SecurityAction::DisconnectCancelled);
        if let Some(id) = id {
            focus_later(root, provider_action_of(id));
        }
    });

    let sign_out = Callback::new(move |id: &'static str| {
        let target = state.with_untracked(|state| focus_after_sign_out_of(&state.devices, id));
        act.run(SecurityAction::SignedOut { id });
        focus_later(root, target);
    });

    let ask_sign_out_all = Callback::new(move |_: leptos::ev::MouseEvent| {
        act.run(SecurityAction::SignOutAllAsked);
        focus_later(root, SIGN_OUT_CANCEL.to_string());
    });

    let cancel_sign_out_all = Callback::new(move |()| {
        act.run(SecurityAction::SignOutAllCancelled);
        focus_later(root, SIGN_OUT_ALL.to_string());
    });

    let confirm_sign_out_all = Callback::new(move |()| {
        act.run(SecurityAction::SignOutAllConfirmed);
        focus_later(root, DEVICE_LIST.to_string());
    });

    let switch_two_step = Callback::new(move |is_on: bool| {
        let was_asking = state.with_untracked(|state| state.two_step == TwoStep::ConfirmingOff);
        act.run(SecurityAction::TwoStepSwitched { is_on });
        if was_asking {
            focus_later(root, TWO_STEP.to_string());
        }
    });

    let change_code = Callback::new(move |value: String| {
        act.run(SecurityAction::CodeTyped { value });
    });

    let finish_verify = move || {
        act.run(SecurityAction::Verified);
        focus_later(root, TWO_STEP.to_string());
    };

    let verify = Callback::new(move |()| {
        let after = after_of(SecurityAction::VerifyPressed);
        act.run(SecurityAction::VerifyPressed);
        if after.two_step == TwoStep::Verifying {
            timeouts.schedule(finish_verify, VERIFY_MS);
        }
    });

    let turn_off = Callback::new(move |()| {
        act.run(SecurityAction::TurnOffConfirmed);
        focus_later(root, TWO_STEP.to_string());
    });

    // A link or a check on its way belongs to the round it was asked for in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });

    let ways_section_line = move || {
        view! { <Swap swap_key=ways_line>{move || ways_line.get()}</Swap> }
    };

    let sign_out_all_button = move || {
        view! {
            <Show when=move || shows_sign_out_all.get()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-sign-out-all="true"
                    on_click=ask_sign_out_all
                    class=sign_out_all_class
                >
                    "Sign out all others"
                </Button>
            </Show>
        }
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <SettingsFrame
                node_ref=root
                title="Security"
                line="How you sign in to Tidewell Studio, where you are signed in, and the second step that guards your account."
                aside=move || view! { <ReplayButton is_shown=can_replay on_replay=replay label="Replay" /> }
            >
                <SettingsSection title="Ways to sign in" line=ways_section_line>
                    <SignInWays
                        state=state
                        pressed=pressed
                        on_connect=connect
                        on_disconnect=disconnect
                        on_confirm_disconnect=confirm_disconnect
                        on_keep=keep
                    />
                </SettingsSection>
                <SettingsSection
                    title="Signed-in devices"
                    line=|| "Sign out of any device you do not recognise. Places are approximate"
                    action=sign_out_all_button
                >
                    <DeviceList
                        devices=devices
                        other_count=other_count
                        is_confirming_all=is_confirming_all
                        pressed=pressed
                        on_sign_out=sign_out
                        on_cancel_all=cancel_sign_out_all
                        on_confirm_all=confirm_sign_out_all
                    />
                </SettingsSection>
                <SettingsSection
                    title="Two-step verification"
                    line=|| "A code from your phone on top of your sign-in"
                >
                    <TwoStepCard
                        state=state
                        pressed=pressed
                        on_switch=switch_two_step
                        on_code_change=change_code
                        on_verify=verify
                        on_turn_off=turn_off
                    />
                </SettingsSection>
                <LiveRegion message=message />
            </SettingsFrame>
        </ClockGate>
    }
}
