//! An agent run played as a session, as ndekoui's `run-session`: the
//! events of a step land together, the way a backend sends them in one
//! message, and the resting state spreads their times the way the script
//! does.

use crate::agent_run::{RunEvent, RunSnapshot, reduce_run};
use crate::session::SessionStep;

/// The clock a resting state is built on. Any start works: only the gaps
/// between its times show.
pub const RESTING_EPOCH_MS: f64 = 1000.0;

/// Events that land together, the way a backend sends them in one
/// message: one render for all of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunBatch {
    pub events: Vec<RunEvent>,
}

/// A step of a run's script.
pub type RunStep = SessionStep<RunSnapshot, RunBatch>;

/// The batch of `events`.
pub fn batch_of(events: Vec<RunEvent>) -> RunBatch {
    RunBatch { events }
}

/// The agent's step that lands `events` `after` milliseconds after the
/// previous step.
pub fn batch(after: f64, events: Vec<RunEvent>) -> RunStep {
    let action = batch_of(events);
    SessionStep::new(after, action)
}

/// The run once every event of `action` landed, stamped `now`.
pub fn apply_batch_at(run: &RunSnapshot, action: &RunBatch, now: f64) -> RunSnapshot {
    let mut next = run.clone();
    for event in &action.events {
        let landed = event.clone();
        next = reduce_run(next, landed, now);
    }
    next
}

/// The state a script ends on, with its times spread the way the script
/// spreads them. It is what a piece shows under reduced motion, where
/// nothing plays.
pub fn resting_of<S, A>(
    initial: S,
    script: &[SessionStep<S, A>],
    apply_at: impl Fn(&S, &A, f64) -> S,
) -> S {
    let mut state = initial;
    let mut now = RESTING_EPOCH_MS;
    for step in script {
        now += step.after;
        state = apply_at(&state, &step.action, now);
    }
    state
}
