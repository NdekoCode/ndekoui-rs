use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{DEMO_EMAIL, DEMO_READING, LIVE_INCIDENT, Reading, ServiceId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subscription {
    Idle,
    Invalid,
    Busy,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusState {
    pub selected: ServiceId,
    /// How many updates of the live incident are out: 0 before it starts, 4
    /// once it is resolved.
    pub updates_out: usize,
    /// The day the demonstration reads on an uptime bar.
    pub reading: Option<Reading>,
    pub email: String,
    pub subscription: Subscription,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusAction {
    Selected(ServiceId),
    Updated(usize),
    Read(Option<Reading>),
    Typed(String),
    Subscribe,
    Subscribed,
    Unsubscribed,
}

type Step = SessionStep<StatusState, StatusAction>;

fn initial() -> StatusState {
    StatusState {
        selected: ServiceId::Models,
        updates_out: 0,
        reading: None,
        email: String::new(),
        subscription: Subscription::Idle,
    }
}

/// The fault lasts from the first update until traffic moves to the second
/// model.
const TRAFFIC_MOVED_AT: usize = 3;

fn resolved_at() -> usize {
    LIVE_INCIDENT.updates.len()
}

pub fn is_fault_open(state: &StatusState) -> bool {
    let has_started = state.updates_out > 0;
    let is_resolved = state.updates_out >= resolved_at();
    has_started && !is_resolved
}

pub fn is_slow_now(state: &StatusState) -> bool {
    let has_started = state.updates_out > 0;
    let has_moved = state.updates_out >= TRAFFIC_MOVED_AT;
    has_started && !has_moved
}

pub fn has_incident_today(state: &StatusState) -> bool {
    state.updates_out > 0
}

fn is_inner_dot(index: usize, letter: char, last: usize) -> bool {
    let is_dot = letter == '.';
    let has_before = index > 0;
    let has_after = index < last;
    is_dot && has_before && has_after
}

/// Whether `domain` has a dot with something on each side of it.
fn has_inner_dot(domain: &str) -> bool {
    let last = domain.len().saturating_sub(1);
    let mut letters = domain.char_indices();
    letters.any(|(index, letter)| is_inner_dot(index, letter, last))
}

/// Whether `text` reads as an address once trimmed: no space, one `@` with
/// something before it, and a dot inside what follows, as React's
/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`.
pub fn is_email(text: &str) -> bool {
    let trimmed = text.trim();
    let has_space = trimmed.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    if local.is_empty() {
        return false;
    }
    if domain.contains('@') {
        return false;
    }
    has_inner_dot(domain)
}

/// An update only follows the one before it, so the incident never skips
/// a stage.
fn updated(state: &StatusState, updates_out: usize) -> StatusState {
    let is_next = updates_out == state.updates_out + 1;
    if !is_next {
        return state.clone();
    }
    StatusState {
        updates_out,
        ..state.clone()
    }
}

fn is_locked(state: &StatusState) -> bool {
    let is_busy = state.subscription == Subscription::Busy;
    let is_done = state.subscription == Subscription::Done;
    is_busy || is_done
}

fn typed(state: &StatusState, text: &str) -> StatusState {
    if is_locked(state) {
        return state.clone();
    }
    StatusState {
        email: text.to_string(),
        subscription: Subscription::Idle,
        ..state.clone()
    }
}

fn subscribe(state: &StatusState) -> StatusState {
    if is_locked(state) {
        return state.clone();
    }
    if !is_email(&state.email) {
        return StatusState {
            subscription: Subscription::Invalid,
            ..state.clone()
        };
    }
    let email = state.email.trim().to_string();
    StatusState {
        email,
        subscription: Subscription::Busy,
        ..state.clone()
    }
}

fn subscribed(state: &StatusState) -> StatusState {
    if state.subscription != Subscription::Busy {
        return state.clone();
    }
    StatusState {
        subscription: Subscription::Done,
        ..state.clone()
    }
}

fn reducer(state: &StatusState, action: &StatusAction) -> StatusState {
    match action {
        StatusAction::Selected(id) => StatusState {
            selected: *id,
            ..state.clone()
        },
        StatusAction::Updated(updates_out) => updated(state, *updates_out),
        StatusAction::Read(reading) => StatusState {
            reading: *reading,
            ..state.clone()
        },
        StatusAction::Typed(text) => typed(state, text),
        StatusAction::Subscribe => subscribe(state),
        StatusAction::Subscribed => subscribed(state),
        StatusAction::Unsubscribed => StatusState {
            email: String::new(),
            subscription: Subscription::Idle,
            ..state.clone()
        },
    }
}

const CHUNK: usize = 3;

fn delay_of_chunk(index: usize) -> f64 {
    if index == 0 {
        return 1300.0;
    }
    70.0
}

/// The address typed three letters at a time.
fn typing_steps() -> Vec<Step> {
    let mut steps = Vec::new();
    let last = DEMO_EMAIL.len() + CHUNK;
    for end in (CHUNK..last).step_by(CHUNK) {
        let kept = end.min(DEMO_EMAIL.len());
        let text = DEMO_EMAIL[..kept].to_string();
        let after = delay_of_chunk(steps.len());
        let step = SessionStep::new(after, StatusAction::Typed(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

/// How long the subscription takes to be confirmed.
pub const CONFIRM_MS: u32 = 1000;

const LOOP_AFTER_MS: f64 = 3600.0;

fn script() -> Vec<Step> {
    let mut steps = vec![
        SessionStep::new(1500.0, StatusAction::Updated(1)),
        SessionStep::new(1900.0, StatusAction::Updated(2)),
        SessionStep::new(1500.0, StatusAction::Selected(ServiceId::Vectors))
            .by(StepBy::Demo)
            .press("service-vectors"),
        SessionStep::new(1300.0, StatusAction::Read(Some(DEMO_READING))).by(StepBy::Demo),
        SessionStep::new(2000.0, StatusAction::Read(None)).by(StepBy::Demo),
        SessionStep::new(500.0, StatusAction::Updated(3)),
        SessionStep::new(1500.0, StatusAction::Selected(ServiceId::Models))
            .by(StepBy::Demo)
            .press("service-models"),
        SessionStep::new(1900.0, StatusAction::Updated(4)),
    ];
    steps.extend(typing_steps());
    steps.extend([
        SessionStep::new(500.0, StatusAction::Subscribe)
            .by(StepBy::Demo)
            .press("subscribe"),
        SessionStep::new(f64::from(CONFIRM_MS), StatusAction::Subscribed),
    ]);
    steps
}

/// Under reduced motion the incident is resolved, with its four updates to
/// read.
fn resting() -> StatusState {
    StatusState {
        updates_out: resolved_at(),
        ..initial()
    }
}

/// The status page's session.
pub fn session() -> SessionConfig<StatusState, StatusAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
