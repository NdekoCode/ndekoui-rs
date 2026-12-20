use crate::components::lib::agent_run::format_duration;

use super::flow::{
    edge_id_of, first_of, join_after, output_named, rest_after, step_of, successor_of, with_inside,
};
use super::model::{BranchOutput, BranchStep, Step, StepKind, Workflow};
use super::run::{
    Beat, BeatKind, Decision, Run, RunPhase, StepRun, StepStatus, fails_now, stopped_run,
    try_ms_of, waiting_id_of,
};
use super::samples::{FAILED_TRY_MS, Sample, result_of, sample_of};

#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub run: Run,
    /// The one line a screen reader hears about the beat. Empty when there is nothing to say.
    pub spoken: String,
}

const STOPPED_LINE: &str = "The run stopped: its next step was removed";

const ALLOWED_NOTE: &str = "Allowed by you";

const DENIED_NOTE: &str = "Denied by you";

const DENIED_ON_TRUNK: &str = "Denied. The run stops here";

const DENIED_IN_BRANCH: &str =
    "Denied. The branch stops here and the reply says a person will follow up";

const NO_ANSWER: &str = "It did not answer";

fn unchanged(run: &Run) -> Outcome {
    Outcome {
        run: run.clone(),
        spoken: String::new(),
    }
}

fn with_step(run: &Run, id: &str, step_run: StepRun) -> Run {
    let mut next = run.clone();
    next.steps.insert(id.to_string(), step_run);
    next
}

fn skipped_step_run() -> StepRun {
    StepRun {
        status: StepStatus::Skipped,
        ms: 0.0,
        usd: 0.0,
        note: None,
    }
}

fn with_skipped(run: &Run, skipped: &[Step]) -> Run {
    let mut next = run.clone();
    for step in skipped {
        let id = step.id().to_string();
        next.steps.insert(id, skipped_step_run());
    }
    next
}

/// The time a step already spent in this run: the failed try before a retry.
fn spent_ms_of(run: &Run, id: &str) -> f64 {
    let Some(step_run) = run.steps.get(id) else {
        return 0.0;
    };
    step_run.ms
}

fn stopped(run: &Run) -> Outcome {
    let ended = stopped_run(run);
    Outcome {
        run: ended,
        spoken: STOPPED_LINE.to_string(),
    }
}

/// The run takes the edge out of a step, then goes on with what it leads to or ends there.
fn handed_over(run: &Run, target: Option<&Step>, edge_id: String, spoken: &str) -> Outcome {
    let mut taken = run.taken.clone();
    taken.push(edge_id);
    let Some(target) = target else {
        let total = format_duration(run.duration_ms);
        let ended = Run {
            taken,
            phase: RunPhase::Done,
            next: None,
            ..run.clone()
        };
        return Outcome {
            run: ended,
            spoken: format!("{spoken}. Run finished in {total}"),
        };
    };
    let next = Beat {
        kind: BeatKind::Start,
        step_id: target.id().to_string(),
    };
    let going = Run {
        taken,
        next: Some(next),
        ..run.clone()
    };
    Outcome {
        run: going,
        spoken: spoken.to_string(),
    }
}

fn streaming_id_of(step: &Step) -> Option<String> {
    let Step::Agent(agent) = step else {
        return None;
    };
    if !agent.agent.streams {
        return None;
    }
    Some(agent.id.clone())
}

/// How the live region names what an approval asks: the request of the sample, else the step.
fn asked_of(run: &Run, step: &Step) -> String {
    let sample = sample_of(run.sample_id);
    let Some(request) = &sample.request else {
        return step.name().to_string();
    };
    request.spoken.to_string()
}

fn waiting_on(run: &Run, step: &Step) -> Outcome {
    let asked = asked_of(run, step);
    let step_run = StepRun {
        status: StepStatus::Waiting,
        ms: 0.0,
        usd: 0.0,
        note: Some("Waiting for you".to_string()),
    };
    let waiting = with_step(run, step.id(), step_run);
    let paused = Run {
        phase: RunPhase::Waiting,
        next: None,
        ..waiting
    };
    Outcome {
        run: paused,
        spoken: format!("Waiting for you: {asked}"),
    }
}

fn started_step(run: &Run, step: &Step) -> Outcome {
    if step.kind() == StepKind::Approval {
        return waiting_on(run, step);
    }
    let step_run = StepRun {
        status: StepStatus::Running,
        ms: 0.0,
        usd: 0.0,
        note: None,
    };
    let running = with_step(run, step.id(), step_run);
    let next = Beat {
        kind: BeatKind::Finish,
        step_id: step.id().to_string(),
    };
    let streaming_id = streaming_id_of(step);
    let started = Run {
        next: Some(next),
        streaming_id,
        ..running
    };
    unchanged(&started)
}

fn retried_step(run: &Run, step: &Step) -> Outcome {
    let spent_ms = spent_ms_of(run, step.id());
    let step_run = StepRun {
        status: StepStatus::Retrying,
        ms: spent_ms,
        usd: 0.0,
        note: Some("Trying again".to_string()),
    };
    let retrying = with_step(run, step.id(), step_run);
    let next = Beat {
        kind: BeatKind::Finish,
        step_id: step.id().to_string(),
    };
    let retried = Run {
        next: Some(next),
        ..retrying
    };
    unchanged(&retried)
}

fn error_of(sample: &Sample) -> &'static str {
    let Some(failure) = &sample.failure else {
        return NO_ANSWER;
    };
    failure.error
}

fn failed_step(run: &Run, step: &Step, sample: &Sample) -> Outcome {
    let error = error_of(sample);
    let step_run = StepRun {
        status: StepStatus::Failed,
        ms: FAILED_TRY_MS,
        usd: 0.0,
        note: Some(error.to_string()),
    };
    let failed = with_step(run, step.id(), step_run);
    let next = Beat {
        kind: BeatKind::Retry,
        step_id: step.id().to_string(),
    };
    let retrying = Run {
        next: Some(next),
        ..failed
    };
    let name = step.name();
    Outcome {
        run: retrying,
        spoken: format!("{name} failed: {error}. Trying again"),
    }
}

fn done_note_of(step: &Step, was_retried: bool) -> Option<String> {
    if was_retried {
        return Some("Done on the second try".to_string());
    }
    if step.kind() == StepKind::Wait {
        return Some("A test run does not wait".to_string());
    }
    if step.kind() == StepKind::Loop {
        return Some("A test run plays it once".to_string());
    }
    None
}

fn inside_of_output(output: &BranchOutput) -> Vec<Step> {
    let mut inside = Vec::new();
    for step in &output.steps {
        let held = with_inside(step);
        inside.extend(held);
    }
    inside
}

/// The steps of every output of `branch` but the one taken.
fn left_out_of(branch: &BranchStep, taken: &BranchOutput) -> Vec<Step> {
    let mut left_out = Vec::new();
    for other in &branch.outputs {
        if other.id == taken.id {
            continue;
        }
        let inside = inside_of_output(other);
        left_out.extend(inside);
    }
    left_out
}

/// A branch takes the output that carries the topic of the sample, or its last one when none
/// does.
fn routed(run: &Run, workflow: &Workflow, branch: &BranchStep, sample: &Sample) -> Outcome {
    let named = output_named(branch, sample.topic);
    let output = named.or_else(|| branch.outputs.last());
    let Some(output) = output else {
        return stopped(run);
    };
    let left_out = left_out_of(branch, output);
    let skipped = with_skipped(run, &left_out);
    let spent_ms = spent_ms_of(&skipped, &branch.id);
    let note = format!("Took {}", output.label);
    let step_run = StepRun {
        status: StepStatus::Done,
        ms: spent_ms,
        usd: 0.0,
        note: Some(note),
    };
    let mut noted = with_step(&skipped, &branch.id, step_run);
    noted.choices.insert(branch.id.clone(), output.id.clone());
    let target = first_of(workflow, branch, output);
    let edge_id = edge_id_of(&branch.id, Some(output.id.as_str()));
    let spoken = format!("{} took {}", branch.name, output.label);
    handed_over(&noted, target.as_ref(), edge_id, &spoken)
}

fn was_retried_in(run: &Run, id: &str) -> bool {
    let Some(before) = run.steps.get(id) else {
        return false;
    };
    before.status == StepStatus::Retrying
}

fn finished_step(run: &Run, workflow: &Workflow, step: &Step) -> Outcome {
    let sample = sample_of(run.sample_id);
    if fails_now(run, step, sample) {
        return failed_step(run, step, sample);
    }
    let was_retried = was_retried_in(run, step.id());
    let spent_ms = spent_ms_of(run, step.id());
    let result = result_of(sample, step);
    let try_ms = try_ms_of(step, sample, run.decision);
    let ms = spent_ms + try_ms;
    let note = done_note_of(step, was_retried);
    let step_run = StepRun {
        status: StepStatus::Done,
        ms,
        usd: result.usd,
        note,
    };
    let done = with_step(run, step.id(), step_run);
    let duration_ms = run.duration_ms + ms;
    let cost_usd = run.cost_usd + result.usd;
    let counted = Run {
        streaming_id: None,
        duration_ms,
        cost_usd,
        ..done
    };
    if let Step::Branch(branch) = step {
        return routed(&counted, workflow, branch, sample);
    }
    let target = successor_of(workflow, step.id());
    let edge_id = edge_id_of(step.id(), None);
    let took = format_duration(ms);
    let spoken = format!("{} done in {took}", step.name());
    handed_over(&counted, target.as_ref(), edge_id, &spoken)
}

pub fn advanced_run(run: &Run, workflow: &Workflow) -> Outcome {
    if run.phase != RunPhase::Running {
        return unchanged(run);
    }
    let Some(beat) = run.next.clone() else {
        return unchanged(run);
    };
    let played = Run {
        beat: run.beat + 1,
        ..run.clone()
    };
    let Some(step) = step_of(workflow, Some(beat.step_id.as_str())) else {
        return stopped(&played);
    };
    match beat.kind {
        BeatKind::Start => started_step(&played, step),
        BeatKind::Retry => retried_step(&played, step),
        BeatKind::Finish => finished_step(&played, workflow, step),
    }
}

fn allowed(run: &Run, workflow: &Workflow, step: &Step) -> Outcome {
    let step_run = StepRun {
        status: StepStatus::Done,
        ms: 0.0,
        usd: 0.0,
        note: Some(ALLOWED_NOTE.to_string()),
    };
    let allowed = with_step(run, step.id(), step_run);
    let target = successor_of(workflow, step.id());
    let edge_id = edge_id_of(step.id(), None);
    handed_over(&allowed, target.as_ref(), edge_id, ALLOWED_NOTE)
}

fn denied(run: &Run, workflow: &Workflow, step: &Step) -> Outcome {
    let step_run = StepRun {
        status: StepStatus::Denied,
        ms: 0.0,
        usd: 0.0,
        note: Some(DENIED_NOTE.to_string()),
    };
    let denied = with_step(run, step.id(), step_run);
    let left_out = rest_after(workflow, step.id());
    let skipped = with_skipped(&denied, &left_out);
    let Some(target) = join_after(workflow, step.id()) else {
        let ended = Run {
            phase: RunPhase::Stopped,
            next: None,
            ..skipped
        };
        return Outcome {
            run: ended,
            spoken: DENIED_ON_TRUNK.to_string(),
        };
    };
    let next = Beat {
        kind: BeatKind::Start,
        step_id: target.id().to_string(),
    };
    let going = Run {
        next: Some(next),
        ..skipped
    };
    Outcome {
        run: going,
        spoken: DENIED_IN_BRANCH.to_string(),
    }
}

/// Allow lets the run go on. Deny stops its branch there: what was left of the branch is skipped
/// and the run goes on from the step where the branches join, or ends when the approval sat on
/// the trunk.
pub fn decided_run(run: &Run, workflow: &Workflow, decision: Decision) -> Outcome {
    if run.phase != RunPhase::Waiting {
        return unchanged(run);
    }
    let waiting_id = waiting_id_of(run);
    let Some(step) = step_of(workflow, waiting_id.as_deref()) else {
        return stopped(run);
    };
    let answered = Run {
        phase: RunPhase::Running,
        decision: Some(decision),
        ..run.clone()
    };
    if decision == Decision::Approved {
        return allowed(&answered, workflow, step);
    }
    denied(&answered, workflow, step)
}
