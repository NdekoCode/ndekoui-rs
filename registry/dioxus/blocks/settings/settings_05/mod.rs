pub mod data;
pub mod devices;
pub mod session;
pub mod settings_frame;
pub mod sign_in_ways;
pub mod two_step;

use dioxus::prelude::*;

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

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it. A script moves the
/// focus, since Dioxus desktop and mobile run Rust outside the page.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const target = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`);
  target?.focus();
});
"#;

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

/// A security page: the accounts that sign the person in, the devices signed in, and two-step
/// verification. The last way in, every other device and two-step going off each ask before they
/// go; the demonstration walks through all three sections.
#[component]
pub fn Settings05() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let other_count = other_count_of(&state);
    let has_others = other_count > 0;
    let shows_sign_out_all = has_others && !state.is_confirming_all;
    let ways_line = ways_line_of(&state);
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let is_sign_out_all_pressed = pressed == Some("sign-out-all");
    let sign_out_all_class = pressed_quiet_of(is_sign_out_all_pressed);

    let connect = move |id: ProviderId| {
        session.act(SecurityAction::ConnectStarted { id });
        timeouts.schedule(
            move || session.act(SecurityAction::Connected { id }),
            CONNECT_MS,
        );
    };

    let disconnect = move |id: ProviderId| {
        let current = session.state();
        let after = reducer(&current, &SecurityAction::DisconnectAsked { id });
        session.act(SecurityAction::DisconnectAsked { id });
        if after.confirming_id == Some(id) {
            let selector = keep_of(id);
            focus_later(session.mark(), &selector);
        }
    };

    let confirm_disconnect = move |id: ProviderId| {
        session.act(SecurityAction::DisconnectConfirmed { id });
        let selector = provider_action_of(id);
        focus_later(session.mark(), &selector);
    };

    let keep = move |_: ()| {
        let id = session.state().confirming_id;
        session.act(SecurityAction::DisconnectCancelled);
        if let Some(id) = id {
            let selector = provider_action_of(id);
            focus_later(session.mark(), &selector);
        }
    };

    let sign_out = move |id: &'static str| {
        let current = session.state();
        let target = focus_after_sign_out_of(&current.devices, id);
        session.act(SecurityAction::SignedOut { id });
        focus_later(session.mark(), &target);
    };

    let ask_sign_out_all = move |_: MouseEvent| {
        session.act(SecurityAction::SignOutAllAsked);
        focus_later(session.mark(), SIGN_OUT_CANCEL);
    };

    let cancel_sign_out_all = move |_: ()| {
        session.act(SecurityAction::SignOutAllCancelled);
        focus_later(session.mark(), SIGN_OUT_ALL);
    };

    let confirm_sign_out_all = move |_: ()| {
        session.act(SecurityAction::SignOutAllConfirmed);
        focus_later(session.mark(), DEVICE_LIST);
    };

    let switch_two_step = move |is_on: bool| {
        let was_asking = session.state().two_step == TwoStep::ConfirmingOff;
        session.act(SecurityAction::TwoStepSwitched { is_on });
        if was_asking {
            focus_later(session.mark(), TWO_STEP);
        }
    };

    let change_code = move |value: String| session.act(SecurityAction::CodeTyped { value });

    let finish_verify = move || {
        session.act(SecurityAction::Verified);
        focus_later(session.mark(), TWO_STEP);
    };

    let verify = move |_: ()| {
        let current = session.state();
        let after = reducer(&current, &SecurityAction::VerifyPressed);
        session.act(SecurityAction::VerifyPressed);
        if after.two_step == TwoStep::Verifying {
            timeouts.schedule(finish_verify, VERIFY_MS);
        }
    };

    let turn_off = move |_: ()| {
        session.act(SecurityAction::TurnOffConfirmed);
        focus_later(session.mark(), TWO_STEP);
    };

    // A link or a check on its way belongs to the round it was asked for in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            SettingsFrame {
                mark: session.mark(),
                on_mounted: move |event| session.on_mounted(event),
                title: "Security",
                line: "How you sign in to Tidewell Studio, where you are signed in, and the second step that guards your account.",
                aside: rsx! {
                    ReplayButton { is_shown: can_replay, on_replay: replay, label: "Replay" }
                },
                SettingsSection {
                    title: "Ways to sign in",
                    line: rsx! {
                        Swap { swap_key: ways_line.clone(), "{ways_line}" }
                    },
                    SignInWays {
                        state: state.clone(),
                        pressed,
                        on_connect: connect,
                        on_disconnect: disconnect,
                        on_confirm_disconnect: confirm_disconnect,
                        on_keep: keep,
                    }
                }
                SettingsSection {
                    title: "Signed-in devices",
                    line: rsx! { "Sign out of any device you do not recognise. Places are approximate" },
                    action: rsx! {
                        if shows_sign_out_all {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                "data-sign-out-all": "true",
                                onclick: ask_sign_out_all,
                                class: sign_out_all_class,
                                "Sign out all others"
                            }
                        }
                    },
                    DeviceList {
                        devices: state.devices.clone(),
                        other_count,
                        is_confirming_all: state.is_confirming_all,
                        pressed,
                        on_sign_out: sign_out,
                        on_cancel_all: cancel_sign_out_all,
                        on_confirm_all: confirm_sign_out_all,
                    }
                }
                SettingsSection {
                    title: "Two-step verification",
                    line: rsx! { "A code from your phone on top of your sign-in" },
                    TwoStepCard {
                        state: state.clone(),
                        pressed,
                        on_switch: switch_two_step,
                        on_code_change: change_code,
                        on_verify: verify,
                        on_turn_off: turn_off,
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
