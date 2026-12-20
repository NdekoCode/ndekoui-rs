use crate::components::hooks::use_session::{SessionStep, StepBy};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadStatus {
    Error,
    Retrying,
    Recovered,
}

#[derive(Clone, PartialEq)]
pub struct ServerState {
    pub status: LoadStatus,
    /// Retries asked for so far. The page itself was the first try.
    pub attempts: i32,
    pub failures: i32,
    pub is_copied: bool,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum ServerAction {
    Retried,
    Answered { attempt: i32 },
    Copied,
    CopyReset,
}

type Step = SessionStep<ServerState, ServerAction>;

pub const RETRY_MS: u64 = 1500;

/// The simulated server fails the first retry and answers the second.
const SUCCEEDS_ON_ATTEMPT: i32 = 2;

pub fn initial() -> ServerState {
    ServerState {
        status: LoadStatus::Error,
        attempts: 0,
        failures: 0,
        is_copied: false,
        spoken: String::new(),
    }
}

fn tries_line_of(attempts: i32) -> String {
    let tries = attempts + 1;
    format!("Still not working after {tries} tries")
}

fn retried(state: &ServerState) -> ServerState {
    if state.status != LoadStatus::Error {
        return state.clone();
    }
    ServerState {
        status: LoadStatus::Retrying,
        attempts: state.attempts + 1,
        spoken: "Retrying".to_string(),
        ..state.clone()
    }
}

/// An answer only counts for the retry it belongs to.
fn answered(state: &ServerState, attempt: i32) -> ServerState {
    let is_waiting = state.status == LoadStatus::Retrying;
    let is_current = attempt == state.attempts;
    let is_stale = !is_waiting || !is_current;
    if is_stale {
        return state.clone();
    }
    if attempt >= SUCCEEDS_ON_ATTEMPT {
        return ServerState {
            status: LoadStatus::Recovered,
            spoken: "The page loaded".to_string(),
            ..state.clone()
        };
    }
    ServerState {
        status: LoadStatus::Error,
        failures: state.failures + 1,
        spoken: tries_line_of(state.attempts),
        ..state.clone()
    }
}

pub fn reducer(state: &ServerState, action: &ServerAction) -> ServerState {
    match action {
        ServerAction::Retried => retried(state),
        ServerAction::Answered { attempt } => answered(state, *attempt),
        ServerAction::Copied => ServerState {
            is_copied: true,
            spoken: "Error ID copied".to_string(),
            ..state.clone()
        },
        ServerAction::CopyReset => ServerState {
            is_copied: false,
            ..state.clone()
        },
    }
}

const COPY_AFTER_MS: u64 = RETRY_MS + 1300;

/// A person tries again and gets the same error, copies the ID for support, and tries once more.
/// The server answers on its own, whoever pressed.
pub fn script() -> Vec<Step> {
    vec![
        SessionStep::new(1700.0, ServerAction::Retried)
            .by(StepBy::Demo)
            .press("retry"),
        SessionStep::new(COPY_AFTER_MS as f64, ServerAction::Copied)
            .by(StepBy::Demo)
            .press("copy"),
        SessionStep::new(1900.0, ServerAction::Retried)
            .by(StepBy::Demo)
            .press("retry"),
    ]
}

/// Under reduced motion the page shows the error after one retry that failed.
pub fn resting() -> ServerState {
    ServerState {
        status: LoadStatus::Error,
        attempts: 1,
        failures: 1,
        is_copied: false,
        spoken: String::new(),
    }
}

pub const LOOP_AFTER_MS: f64 = (RETRY_MS + 3200) as f64;
