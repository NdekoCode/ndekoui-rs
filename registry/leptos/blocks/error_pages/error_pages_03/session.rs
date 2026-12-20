use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NotifyStatus {
    Idle,
    Saving,
    Confirmed,
}

#[derive(Clone, PartialEq)]
pub struct NotifyState {
    pub email: String,
    pub status: NotifyStatus,
    /// Why the address was refused, shown under the field until it is edited.
    pub error: Option<&'static str>,
    /// Counts the refusals, so the same reason refused twice nudges twice.
    pub refusals: i32,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum NotifyAction {
    Typed { value: String },
    Submitted,
    Saved,
    Edited,
}

type Step = SessionStep<NotifyState, NotifyAction>;

pub const SAVE_MS: u64 = 1200;

/// The shortest ending an address takes after its last dot, as `.io`.
const MIN_ENDING_LENGTH: usize = 2;

pub fn initial() -> NotifyState {
    NotifyState {
        email: String::new(),
        status: NotifyStatus::Idle,
        error: None,
        refusals: 0,
        spoken: String::new(),
    }
}

fn is_ending_character(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_separator = character == '.' || character == '@';
    !is_space && !is_separator
}

/// Whether the domain ends with a dot and two characters or more, as `/\.[^\s.@]{2,}$/`.
fn has_ending(domain: &str) -> bool {
    let Some((_, ending)) = domain.rsplit_once('.') else {
        return false;
    };
    let is_long = ending.chars().count() >= MIN_ENDING_LENGTH;
    let is_clean = ending.chars().all(is_ending_character);
    is_long && is_clean
}

pub fn error_of(email: &str) -> Option<&'static str> {
    let address = email.trim();
    if address.is_empty() {
        return Some("Enter the address we should write to");
    }
    let parts = address.split('@').collect::<Vec<&str>>();
    let has_one_at = parts.len() == 2;
    let has_name = parts.first().is_some_and(|name| !name.is_empty());
    let domain = parts.get(1).copied().unwrap_or_default();
    let has_domain = !domain.is_empty();
    let is_shaped = has_one_at && has_name && has_domain;
    if !is_shaped {
        return Some("An address has a name, an @ and a domain, like maya@clinic.com");
    }
    if !has_ending(domain) {
        return Some("Add the ending of the address, such as .com");
    }
    None
}

fn submitted(state: &NotifyState) -> NotifyState {
    if state.status != NotifyStatus::Idle {
        return state.clone();
    }
    if let Some(error) = error_of(&state.email) {
        return NotifyState {
            error: Some(error),
            refusals: state.refusals + 1,
            spoken: error.to_string(),
            ..state.clone()
        };
    }
    NotifyState {
        status: NotifyStatus::Saving,
        spoken: "Saving your address".to_string(),
        ..state.clone()
    }
}

fn saved(state: &NotifyState) -> NotifyState {
    if state.status != NotifyStatus::Saving {
        return state.clone();
    }
    let address = state.email.trim();
    NotifyState {
        status: NotifyStatus::Confirmed,
        spoken: format!("We will email {address} when booking opens again"),
        ..state.clone()
    }
}

pub fn reducer(state: &NotifyState, action: &NotifyAction) -> NotifyState {
    match action {
        NotifyAction::Typed { value } => NotifyState {
            email: value.clone(),
            error: None,
            ..state.clone()
        },
        NotifyAction::Submitted => submitted(state),
        NotifyAction::Saved => saved(state),
        NotifyAction::Edited => NotifyState {
            status: NotifyStatus::Idle,
            spoken: String::new(),
            ..state.clone()
        },
    }
}

const KEY_MS: u64 = 65;

const FIRST_TRY: &str = "maya@harbourphysio";

const ENDING: &str = ".com";

fn typing(text: &str, from: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            let typed = format!("{from}{value}");
            SessionStep::new(after as f64, NotifyAction::Typed { value: typed }).by(StepBy::Demo)
        })
        .collect()
}

fn notify(after: f64) -> Step {
    SessionStep::new(after, NotifyAction::Submitted)
        .by(StepBy::Demo)
        .press("notify")
}

/// A person leaves out the ending of the address and is told so, adds it, and is put on the list.
/// The address is saved on its own once it is sent.
pub fn script() -> Vec<Step> {
    [
        typing(FIRST_TRY, "", 1600),
        vec![notify(650.0)],
        typing(ENDING, FIRST_TRY, 1500),
        vec![notify(600.0)],
    ]
    .concat()
}

/// Under reduced motion the address is on the list, with the way back to the form.
pub fn resting() -> NotifyState {
    NotifyState {
        email: format!("{FIRST_TRY}{ENDING}"),
        status: NotifyStatus::Confirmed,
        error: None,
        refusals: 1,
        spoken: String::new(),
    }
}

pub const LOOP_AFTER_MS: f64 = (SAVE_MS + 3600) as f64;
