use crate::agent_run::{RunEvent, RunSnapshot, reduce_run};
use crate::session::SessionStep;

pub const RESTING_EPOCH_MS: f64 = 1000.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunBatch {
    pub events: Vec<RunEvent>,
}

pub type RunStep = SessionStep<RunSnapshot, RunBatch>;

pub fn batch_of(events: Vec<RunEvent>) -> RunBatch {
    RunBatch { events }
}

pub fn batch(after: f64, events: Vec<RunEvent>) -> RunStep {
    let action = batch_of(events);
    SessionStep::new(after, action)
}

pub fn apply_batch_at(run: &RunSnapshot, action: &RunBatch, now: f64) -> RunSnapshot {
    let mut next = run.clone();
    for event in &action.events {
        let landed = event.clone();
        next = reduce_run(next, landed, now);
    }
    next
}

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
