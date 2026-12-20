use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{
    CODE_LENGTH, DEVICES, LinkStatus, PROVIDERS, Provider, ProviderId, SignedInDevice, TODAY,
};

/// Off, being set up, checking the first code, on, or asking before it goes off.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TwoStep {
    Off,
    Setup,
    Verifying,
    On,
    ConfirmingOff,
}

#[derive(Clone, PartialEq)]
pub struct SecurityState {
    pub providers: [Provider; 3],
    /// The provider whose Disconnect waits for a confirm, because it is the last way in.
    pub confirming_id: Option<ProviderId>,
    pub devices: Vec<SignedInDevice>,
    pub is_confirming_all: bool,
    pub two_step: TwoStep,
    pub code: String,
    pub code_error: Option<String>,
    pub attempts: u32,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum SecurityAction {
    ConnectStarted { id: ProviderId },
    Connected { id: ProviderId },
    DisconnectAsked { id: ProviderId },
    DisconnectConfirmed { id: ProviderId },
    DisconnectCancelled,
    SignedOut { id: &'static str },
    SignOutAllAsked,
    SignOutAllCancelled,
    SignOutAllConfirmed,
    TwoStepSwitched { is_on: bool },
    CodeTyped { value: String },
    VerifyPressed,
    Verified,
    TurnOffConfirmed,
}

type Step = SessionStep<SecurityState, SecurityAction>;

/// How long a provider takes to send the person back once they allowed the link.
pub const CONNECT_MS: u64 = 1100;

/// How long the first code takes to be checked.
pub const VERIFY_MS: u64 = 900;

pub const LOOP_AFTER_MS: f64 = 3400.0;

pub fn initial() -> SecurityState {
    SecurityState {
        providers: PROVIDERS,
        confirming_id: None,
        devices: DEVICES.to_vec(),
        is_confirming_all: false,
        two_step: TwoStep::Off,
        code: String::new(),
        code_error: None,
        attempts: 0,
        spoken: String::new(),
    }
}

fn provider_of(state: &SecurityState, id: ProviderId) -> Option<Provider> {
    let found = state.providers.iter().find(|provider| provider.id == id);
    found.copied()
}

fn is_connected(provider: &Provider) -> bool {
    provider.status == LinkStatus::Connected
}

pub fn connected_count_of(state: &SecurityState) -> usize {
    let connected = state
        .providers
        .iter()
        .filter(|provider| is_connected(provider));
    connected.count()
}

pub fn other_count_of(state: &SecurityState) -> usize {
    let others = state.devices.iter().filter(|device| !device.is_this_device);
    others.count()
}

pub fn is_two_step_switched_on(two_step: TwoStep) -> bool {
    let is_off = two_step == TwoStep::Off;
    let is_asking = two_step == TwoStep::ConfirmingOff;
    !is_off && !is_asking
}

fn with_provider(
    state: &SecurityState,
    id: ProviderId,
    change: impl Fn(&mut Provider),
) -> SecurityState {
    let mut next = state.clone();
    for provider in next.providers.iter_mut() {
        if provider.id == id {
            change(provider);
        }
    }
    next
}

fn has_status(provider: Option<Provider>, status: LinkStatus) -> Option<Provider> {
    let provider = provider?;
    if provider.status != status {
        return None;
    }
    Some(provider)
}

fn connect_started(state: &SecurityState, id: ProviderId) -> SecurityState {
    let found = provider_of(state, id);
    let Some(provider) = has_status(found, LinkStatus::Disconnected) else {
        return state.clone();
    };
    let next = with_provider(state, id, |provider| {
        provider.status = LinkStatus::Connecting
    });
    SecurityState {
        confirming_id: None,
        spoken: format!("Connecting {}", provider.name),
        ..next
    }
}

fn connected(state: &SecurityState, id: ProviderId) -> SecurityState {
    let found = provider_of(state, id);
    let Some(provider) = has_status(found, LinkStatus::Connecting) else {
        return state.clone();
    };
    let next = with_provider(state, id, |provider| {
        provider.status = LinkStatus::Connected;
        provider.connected_since = TODAY;
    });
    SecurityState {
        spoken: format!("{} connected", provider.name),
        ..next
    }
}

fn disconnected(state: &SecurityState, id: ProviderId) -> SecurityState {
    let found = provider_of(state, id);
    let Some(provider) = has_status(found, LinkStatus::Connected) else {
        return state.clone();
    };
    let next = with_provider(state, id, |provider| {
        provider.status = LinkStatus::Disconnected;
    });
    SecurityState {
        confirming_id: None,
        spoken: format!("{} disconnected", provider.name),
        ..next
    }
}

/// The last way in is never removed by one press: it asks first.
fn disconnect_asked(state: &SecurityState, id: ProviderId) -> SecurityState {
    let is_last_way = connected_count_of(state) == 1;
    if !is_last_way {
        return disconnected(state, id);
    }
    let found = provider_of(state, id);
    let Some(provider) = has_status(found, LinkStatus::Connected) else {
        return state.clone();
    };
    SecurityState {
        confirming_id: Some(id),
        spoken: format!(
            "{} is your only way to sign in. Confirm to disconnect it",
            provider.name
        ),
        ..state.clone()
    }
}

fn signed_out(state: &SecurityState, id: &str) -> SecurityState {
    let found = state.devices.iter().find(|candidate| candidate.id == id);
    let Some(device) = found.copied() else {
        return state.clone();
    };
    if device.is_this_device {
        return state.clone();
    }
    let devices: Vec<SignedInDevice> = state
        .devices
        .iter()
        .filter(|candidate| candidate.id != id)
        .copied()
        .collect();
    let has_others_left = devices.iter().any(|candidate| !candidate.is_this_device);
    let is_confirming_all = state.is_confirming_all && has_others_left;
    SecurityState {
        devices,
        is_confirming_all,
        spoken: format!("Signed out of {}", device.device),
        ..state.clone()
    }
}

pub fn devices_word_of(count: usize) -> String {
    if count == 1 {
        return "1 other device".to_string();
    }
    format!("{count} other devices")
}

fn sign_out_all_confirmed(state: &SecurityState) -> SecurityState {
    let other_count = other_count_of(state);
    let devices: Vec<SignedInDevice> = state
        .devices
        .iter()
        .filter(|device| device.is_this_device)
        .copied()
        .collect();
    let word = devices_word_of(other_count);
    SecurityState {
        devices,
        is_confirming_all: false,
        spoken: format!("Signed out of {word}"),
        ..state.clone()
    }
}

fn switched_on(state: &SecurityState) -> SecurityState {
    if state.two_step == TwoStep::Off {
        return SecurityState {
            two_step: TwoStep::Setup,
            code: String::new(),
            code_error: None,
            spoken: "Two-step setup opened".to_string(),
            ..state.clone()
        };
    }
    if state.two_step == TwoStep::ConfirmingOff {
        return SecurityState {
            two_step: TwoStep::On,
            spoken: "Two-step verification stays on".to_string(),
            ..state.clone()
        };
    }
    state.clone()
}

/// Leaving the setup unfinished turns it off at once; turning it off once it is on asks first.
fn switched_off(state: &SecurityState) -> SecurityState {
    if state.two_step == TwoStep::On {
        return SecurityState {
            two_step: TwoStep::ConfirmingOff,
            spoken: "Confirm to turn off two-step verification".to_string(),
            ..state.clone()
        };
    }
    let is_setting_up = state.two_step == TwoStep::Setup;
    if is_setting_up {
        return SecurityState {
            two_step: TwoStep::Off,
            spoken: "Two-step setup closed".to_string(),
            ..state.clone()
        };
    }
    state.clone()
}

fn two_step_switched(state: &SecurityState, is_on: bool) -> SecurityState {
    if is_on {
        return switched_on(state);
    }
    switched_off(state)
}

fn verify_pressed(state: &SecurityState) -> SecurityState {
    if state.two_step != TwoStep::Setup {
        return state.clone();
    }
    let is_complete = state.code.chars().count() == CODE_LENGTH;
    if !is_complete {
        let problem = format!("Enter the {CODE_LENGTH} digits your app shows");
        return SecurityState {
            code_error: Some(problem.clone()),
            attempts: state.attempts + 1,
            spoken: problem,
            ..state.clone()
        };
    }
    SecurityState {
        two_step: TwoStep::Verifying,
        spoken: "Checking the code".to_string(),
        ..state.clone()
    }
}

fn verified(state: &SecurityState) -> SecurityState {
    if state.two_step != TwoStep::Verifying {
        return state.clone();
    }
    SecurityState {
        two_step: TwoStep::On,
        code: String::new(),
        spoken: "Two-step verification is on".to_string(),
        ..state.clone()
    }
}

pub fn reducer(state: &SecurityState, action: &SecurityAction) -> SecurityState {
    match action {
        SecurityAction::ConnectStarted { id } => connect_started(state, *id),
        SecurityAction::Connected { id } => connected(state, *id),
        SecurityAction::DisconnectAsked { id } => disconnect_asked(state, *id),
        SecurityAction::DisconnectConfirmed { id } => disconnected(state, *id),
        SecurityAction::DisconnectCancelled => SecurityState {
            confirming_id: None,
            spoken: String::new(),
            ..state.clone()
        },
        SecurityAction::SignedOut { id } => signed_out(state, id),
        SecurityAction::SignOutAllAsked => SecurityState {
            is_confirming_all: true,
            ..state.clone()
        },
        SecurityAction::SignOutAllCancelled => SecurityState {
            is_confirming_all: false,
            ..state.clone()
        },
        SecurityAction::SignOutAllConfirmed => sign_out_all_confirmed(state),
        SecurityAction::TwoStepSwitched { is_on } => two_step_switched(state, *is_on),
        SecurityAction::CodeTyped { value } => SecurityState {
            code: value.clone(),
            code_error: None,
            ..state.clone()
        },
        SecurityAction::VerifyPressed => verify_pressed(state),
        SecurityAction::Verified => verified(state),
        SecurityAction::TurnOffConfirmed => SecurityState {
            two_step: TwoStep::Off,
            spoken: "Two-step verification is off".to_string(),
            ..state.clone()
        },
    }
}

const DIGIT_MS: u64 = 130;

const SAMPLE_CODE: &str = "428913";

fn code_steps(start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(SAMPLE_CODE);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, DIGIT_MS);
            SessionStep::new(after as f64, SecurityAction::CodeTyped { value }).by(StepBy::Demo)
        })
        .collect()
}

/// The demonstration tries to drop the last way in and keeps it, connects a second account, signs
/// out a device it does not use, then sets up two-step and types the first code. That is where
/// the page rests under reduced motion: every section in use, the code ready to send.
fn before_verify() -> Vec<Step> {
    let google = ProviderId::Google;
    let github = ProviderId::GitHub;
    [
        vec![
            SessionStep::new(1300.0, SecurityAction::DisconnectAsked { id: google })
                .by(StepBy::Demo)
                .press("disconnect-google"),
            SessionStep::new(1900.0, SecurityAction::DisconnectCancelled)
                .by(StepBy::Demo)
                .press("keep-google"),
            SessionStep::new(900.0, SecurityAction::ConnectStarted { id: github })
                .by(StepBy::Demo)
                .press("connect-github"),
            SessionStep::new(CONNECT_MS as f64, SecurityAction::Connected { id: github }),
            SessionStep::new(1400.0, SecurityAction::SignedOut { id: "windows" })
                .by(StepBy::Demo)
                .press("sign-out-windows"),
            SessionStep::new(1500.0, SecurityAction::TwoStepSwitched { is_on: true })
                .by(StepBy::Demo)
                .press("two-step"),
        ],
        code_steps(1300),
    ]
    .concat()
}

pub fn script() -> Vec<Step> {
    [
        before_verify(),
        vec![
            SessionStep::new(600.0, SecurityAction::VerifyPressed)
                .by(StepBy::Demo)
                .press("verify"),
            SessionStep::new(VERIFY_MS as f64, SecurityAction::Verified),
        ],
    ]
    .concat()
}

fn end_of(steps: &[Step]) -> SecurityState {
    let mut state = initial();
    for step in steps {
        state = reducer(&state, &step.action);
    }
    state
}

pub fn resting() -> SecurityState {
    let steps = before_verify();
    let end = end_of(&steps);
    SecurityState {
        spoken: String::new(),
        ..end
    }
}
