use std::collections::BTreeMap;

use ndekoui_leptos::json::JsonValue;

use crate::components::lib::words::words_of;

use super::flow::step_of;
use super::model::{Step, StepKind, Workflow};
use super::samples::{FAILED_TRY_MS, Sample, SampleId, result_of, sample_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Idle,
    Running,
    Waiting,
    Done,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Running,
    Failed,
    Retrying,
    Waiting,
    Done,
    Denied,
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepRun {
    pub status: StepStatus,
    pub ms: f64,
    pub usd: f64,
    /// One line the card shows in place of the kind: what a branch took, why a try failed.
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeatKind {
    Start,
    Finish,
    Retry,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beat {
    pub kind: BeatKind,
    pub step_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// Counts the runs, so what belongs to an earlier one can be told apart.
    pub token: u32,
    pub sample_id: SampleId,
    pub phase: RunPhase,
    /// Counts the beats played in this run: a timer that fires late cannot play one twice.
    pub beat: u32,
    pub next: Option<Beat>,
    pub steps: BTreeMap<String, StepRun>,
    pub taken: Vec<String>,
    pub choices: BTreeMap<String, String>,
    pub streaming_id: Option<String>,
    pub decision: Option<Decision>,
    pub duration_ms: f64,
    pub cost_usd: f64,
}

pub const WORD_MS: f64 = 45.0;

/// A stream is given a little longer than its words need, so its last word lands before the step
/// ends.
const STREAM_MARGIN_MS: f64 = 400.0;

const START_MS: f64 = 500.0;

/// The run waits this long between two steps: the time the dot takes along the edge.
pub const TRAVEL_MS: f64 = 380.0;

/// How long a failure stays on the card before the step tries again.
const RETRY_AFTER_MS: f64 = 800.0;

/// The agent whose answer carries this name writes the email that goes back to the customer.
const REPLY_NAME: &str = "reply";

pub const IDLE_RUN: Run = Run {
    token: 0,
    sample_id: SampleId::Delivery,
    phase: RunPhase::Idle,
    beat: 0,
    next: None,
    steps: BTreeMap::new(),
    taken: Vec::new(),
    choices: BTreeMap::new(),
    streaming_id: None,
    decision: None,
    duration_ms: 0.0,
    cost_usd: 0.0,
};

pub fn is_busy(run: &Run) -> bool {
    run.phase == RunPhase::Running
}

pub fn is_over(run: &Run) -> bool {
    let is_done = run.phase == RunPhase::Done;
    let is_stopped = run.phase == RunPhase::Stopped;
    is_done || is_stopped
}

pub fn has_run(run: &Run) -> bool {
    run.phase != RunPhase::Idle
}

pub fn started_run(run: &Run, workflow: &Workflow, sample_id: SampleId) -> Run {
    let token = run.token + 1;
    let fresh = Run {
        token,
        sample_id,
        ..IDLE_RUN
    };
    let Some(first) = workflow.steps.first() else {
        return Run {
            phase: RunPhase::Done,
            ..fresh
        };
    };
    let next = Beat {
        kind: BeatKind::Start,
        step_id: first.id().to_string(),
    };
    Run {
        phase: RunPhase::Running,
        next: Some(next),
        ..fresh
    }
}

/// The marks of the last run leave the canvas. The count of runs stays, so a late timer still
/// misses.
pub fn cleared_run(run: &Run) -> Run {
    Run {
        token: run.token,
        sample_id: run.sample_id,
        ..IDLE_RUN
    }
}

/// The status a step reached in `run`, if it has one there.
fn status_of(run: &Run, id: &str) -> Option<StepStatus> {
    let step_run = run.steps.get(id)?;
    Some(step_run.status)
}

pub fn waiting_id_of(run: &Run) -> Option<String> {
    let waiting = run
        .steps
        .iter()
        .find(|(_, step_run)| step_run.status == StepStatus::Waiting);
    let (id, _) = waiting?;
    Some(id.clone())
}

fn is_live(step_run: &StepRun) -> bool {
    let status = step_run.status;
    let is_running = status == StepStatus::Running;
    let is_retrying = status == StepStatus::Retrying;
    let is_waiting = status == StepStatus::Waiting;
    let is_at_work = is_running || is_retrying;
    is_at_work || is_waiting
}

pub fn live_id_of(run: &Run) -> Option<String> {
    let live = run.steps.iter().find(|(_, step_run)| is_live(step_run));
    let (id, _) = live?;
    Some(id.clone())
}

/// A failed try is followed by another one: a run that stops in between leaves the step
/// unfinished too.
fn is_unfinished(step_run: &StepRun) -> bool {
    let has_failed_try = step_run.status == StepStatus::Failed;
    is_live(step_run) || has_failed_try
}

/// A run that stops keeps what its steps did and drops what they were still doing: nothing would
/// ever end it, and an Undo that brings the step back would show it at work or waiting for good.
pub fn stopped_run(run: &Run) -> Run {
    let mut steps = BTreeMap::new();
    for (id, step_run) in &run.steps {
        if is_unfinished(step_run) {
            continue;
        }
        steps.insert(id.clone(), step_run.clone());
    }
    Run {
        steps,
        phase: RunPhase::Stopped,
        next: None,
        streaming_id: None,
        ..run.clone()
    }
}

/// A run that waits on a step that is gone has nothing left to wait for.
pub fn reconciled_run(run: &Run, workflow: &Workflow) -> Run {
    if run.phase != RunPhase::Waiting {
        return run.clone();
    }
    let waiting_id = waiting_id_of(run);
    let step = step_of(workflow, waiting_id.as_deref());
    if step.is_some() {
        return run.clone();
    }
    stopped_run(run)
}

/// Only an agent writes prose. The others give a result with named parts.
fn text_of(step: &Step, sample: &Sample, decision: Option<Decision>) -> Option<&'static str> {
    let Step::Agent(agent) = step else {
        return None;
    };
    if agent.agent.output_name != REPLY_NAME {
        let result = result_of(sample, step);
        return result.text;
    }
    if decision == Some(Decision::Denied) {
        return Some(sample.reply_if_denied);
    }
    Some(sample.reply)
}

fn stream_ms_of(text: &str) -> f64 {
    let words = words_of(text);
    let count = words.len() as f64;
    let words_ms = count * WORD_MS;
    words_ms + STREAM_MARGIN_MS
}

fn is_streamed(step: &Step) -> bool {
    let Step::Agent(agent) = step else {
        return false;
    };
    agent.agent.streams
}

/// A step that streams runs for as long as its text takes to arrive.
pub fn try_ms_of(step: &Step, sample: &Sample, decision: Option<Decision>) -> f64 {
    let result = result_of(sample, step);
    let text = text_of(step, sample, decision);
    let has_no_time = result.ms == 0.0;
    let follows_text = is_streamed(step) || has_no_time;
    let Some(text) = text else {
        return result.ms;
    };
    if follows_text {
        return stream_ms_of(text);
    }
    result.ms
}

pub fn fails_now(run: &Run, step: &Step, sample: &Sample) -> bool {
    let is_the_one = sample
        .failure
        .as_ref()
        .is_some_and(|failure| failure.step_id == step.id());
    let status = status_of(run, step.id());
    let is_first_try = status == Some(StepStatus::Running);
    is_the_one && is_first_try
}

fn start_delay_of(run: &Run) -> f64 {
    if run.beat == 0 {
        return START_MS;
    }
    TRAVEL_MS
}

/// How long to wait before the next beat. None while the run has nothing to play.
pub fn delay_of(run: &Run, workflow: &Workflow) -> Option<f64> {
    if run.phase != RunPhase::Running {
        return None;
    }
    let beat = run.next.as_ref()?;
    if beat.kind == BeatKind::Retry {
        return Some(RETRY_AFTER_MS);
    }
    if beat.kind == BeatKind::Start {
        return Some(start_delay_of(run));
    }
    let Some(step) = step_of(workflow, Some(beat.step_id.as_str())) else {
        return Some(0.0);
    };
    let sample = sample_of(run.sample_id);
    if fails_now(run, step, sample) {
        return Some(FAILED_TRY_MS);
    }
    let ms = try_ms_of(step, sample, run.decision);
    Some(ms)
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepExchange {
    pub input: JsonValue,
    pub output: JsonValue,
    pub text: Option<String>,
}

fn decision_value(word: &str) -> JsonValue {
    JsonValue::object([("decision", JsonValue::from(word))])
}

/// What an approval gave: the decision of the person, once there is one.
fn decision_output_of(status: Option<StepStatus>) -> JsonValue {
    if status == Some(StepStatus::Done) {
        return decision_value("approved");
    }
    if status == Some(StepStatus::Denied) {
        return decision_value("denied");
    }
    JsonValue::Object(Vec::new())
}

/// An approval gives what the person decided, so its output is not in the recorded results.
pub fn exchange_of(run: &Run, step: &Step) -> StepExchange {
    let sample = sample_of(run.sample_id);
    let result = result_of(sample, step);
    let written = text_of(step, sample, run.decision);
    let text = written.map(str::to_string);
    if step.kind() != StepKind::Approval {
        return StepExchange {
            input: result.input,
            output: result.output,
            text,
        };
    }
    let status = status_of(run, step.id());
    let output = decision_output_of(status);
    StepExchange {
        input: result.input,
        output,
        text,
    }
}
