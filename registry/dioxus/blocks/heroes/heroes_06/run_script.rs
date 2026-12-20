use ndekoui_dioxus::json::JsonValue;

use crate::components::hooks::use_session::SessionConfig;
use crate::components::lib::agent_run::{
    AgentStatus, CallStatus, PlanStep, PlanStepPatch, RunAgent, RunAgentPatch, RunEvent,
    RunOutcome, RunSnapshot, SeriesSlot, StepStatus, ToolCall, ToolCallPatch,
};
use crate::components::lib::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, reduce_batch, resting_of,
};

use super::data::{AGENT, RUN_TITLE};

const LOOP_AFTER_MS: f64 = 3800.0;

/// Added idle and set running by the first batch, so the run stamps its
/// start.
fn writer() -> RunAgent {
    RunAgent {
        id: AGENT.id.to_string(),
        name: AGENT.name.to_string(),
        series: SeriesSlot::One,
        status: AgentStatus::Idle,
        ..RunAgent::default()
    }
}

fn plan_step(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        status: StepStatus::Upcoming,
        ..PlanStep::default()
    }
}

fn plan() -> Vec<PlanStep> {
    vec![
        plan_step("read", "Read the pull requests merged since 4.1"),
        plan_step("group", "Group the changes by area"),
        plan_step("draft", "Draft the notes and open a pull request"),
    ]
}

fn initial() -> RunSnapshot {
    RunSnapshot {
        id: "release-notes".to_string(),
        title: RUN_TITLE.to_string(),
        agents: vec![writer()],
        plan: plan(),
        ..RunSnapshot::default()
    }
}

fn agent_status(status: AgentStatus) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        ..RunAgentPatch::default()
    };
    let id = AGENT.id.to_string();
    RunEvent::AgentUpdated { id, patch }
}

fn step_status(id: &str, status: StepStatus) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    };
    let id = id.to_string();
    RunEvent::StepUpdated { id, patch }
}

fn call_started(id: &str, tool: &str, label: &str) -> RunEvent {
    let agent_id = AGENT.id.to_string();
    let call = ToolCall {
        id: id.to_string(),
        tool: tool.to_string(),
        label: label.to_string(),
        status: CallStatus::Running,
        agent_id: Some(agent_id),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn call_done(id: &str, output: &str) -> RunEvent {
    let text = output.to_string();
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: Some(JsonValue::String(text)),
        ..ToolCallPatch::default()
    };
    let id = id.to_string();
    RunEvent::CallUpdated { id, patch }
}

/// A plan of three steps that tick in turn, with one call to GitHub and one
/// to Linear on the way.
fn script() -> Vec<RunStep> {
    vec![
        batch(
            700.0,
            vec![
                RunEvent::RunStarted { title: None },
                agent_status(AgentStatus::Running),
                step_status("read", StepStatus::Running),
            ],
        ),
        batch(
            600.0,
            vec![call_started(
                "merged",
                "github",
                "List the pull requests merged since 4.1",
            )],
        ),
        batch(
            1700.0,
            vec![
                call_done("merged", "38 pull requests across 6 areas"),
                step_status("read", StepStatus::Done),
                step_status("group", StepStatus::Running),
            ],
        ),
        batch(
            700.0,
            vec![call_started(
                "issues",
                "linear",
                "Match them to the issues they close",
            )],
        ),
        batch(
            1600.0,
            vec![
                call_done("issues", "31 issues closed, 4 still open"),
                step_status("group", StepStatus::Done),
                step_status("draft", StepStatus::Running),
            ],
        ),
        batch(
            1800.0,
            vec![
                step_status("draft", StepStatus::Done),
                agent_status(AgentStatus::Done),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

/// The run's session. Under reduced motion the run rests finished, with
/// both results to read.
pub fn session() -> SessionConfig<RunSnapshot, RunBatch> {
    let script = script();
    let resting = resting_of(initial(), &script, apply_batch_at);
    SessionConfig::new(reduce_batch, initial(), resting, script, LOOP_AFTER_MS)
}
