use std::sync::OnceLock;

use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::{
    AddedUsage, AgentStatus, ApprovalDecision, CallStatus, PlanStepPatch, RunAgent, RunAgentPatch,
    RunEvent, RunOutcome, RunSnapshot, RunStatus, StepStatus, ToolCall, ToolCallPatch,
    pending_approvals_of, reduce_run,
};
use crate::components::lib::run_session::resting_of;

use super::data::{
    AgentId, LEAD, PLAN_USAGE, POSTING_TASK, RUN_ID, RUN_TITLE, StepId, agent_cost_after,
    agent_task_of, agents, call_seed_of, journal_request, plan_steps,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollTarget {
    Top,
    Fleet,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpsState {
    pub run: RunSnapshot,
    pub focus_agent_id: Option<String>,
    pub scroll_target: ScrollTarget,
    is_stopped: bool,
}

#[derive(Clone, Debug)]
pub enum OpsAction {
    Events(Vec<RunEvent>),
    Decided(ApprovalDecision),
    Focused(Option<String>),
    Scrolled(ScrollTarget),
}

type Step = SessionStep<OpsState, OpsAction>;

/// The call that posts the entries, the one the request holds.
pub const POSTING_CALL: &str = "c7";

const LOOP_AFTER_MS: f64 = 3600.0;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

/// When the page loaded: the resting run's clocks are set from it.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn initial() -> OpsState {
    let run = RunSnapshot {
        id: RUN_ID.to_string(),
        title: RUN_TITLE.to_string(),
        agents: agents(),
        ..RunSnapshot::default()
    };
    OpsState {
        run,
        focus_agent_id: None,
        scroll_target: ScrollTarget::Top,
        is_stopped: false,
    }
}

fn applied_events(run: &RunSnapshot, events: &[RunEvent], now: f64) -> RunSnapshot {
    let mut next = run.clone();
    for event in events {
        let landed = event.clone();
        next = reduce_run(next, landed, now);
    }
    next
}

fn patched_call(run: RunSnapshot, id: &str, change: impl Fn(&mut ToolCall)) -> RunSnapshot {
    let mut next = run;
    for call in &mut next.calls {
        if call.id == id {
            change(call);
        }
    }
    next
}

fn patched_agent(run: RunSnapshot, id: &str, change: impl Fn(&mut RunAgent)) -> RunSnapshot {
    let mut next = run;
    for agent in &mut next.agents {
        if agent.id == id {
            change(agent);
        }
    }
    next
}

fn skipped_step(run: RunSnapshot, id: &str, now: f64) -> RunSnapshot {
    let mut next = run;
    for step in &mut next.plan {
        if step.id == id {
            step.status = StepStatus::Skipped;
            step.ended_at = Some(now);
        }
    }
    next
}

/// Once a person answers, the call and its agent carry on from where they
/// waited: a patch that went through `reduce_run` would stamp their start
/// again and lose the time spent waiting.
fn resumed(run: RunSnapshot) -> RunSnapshot {
    let call = patched_call(run, POSTING_CALL, |call| call.status = CallStatus::Running);
    patched_agent(call, LEAD.value(), |agent| {
        agent.status = AgentStatus::Running
    })
}

fn stopped(run: RunSnapshot, now: f64) -> RunSnapshot {
    let call = patched_call(run, POSTING_CALL, |call| {
        call.status = CallStatus::Failed;
        call.error = Some("Denied by you".to_string());
        call.ended_at = Some(now);
    });
    let step = skipped_step(call, StepId::Post.value(), now);
    let mut cancelled = patched_agent(step, LEAD.value(), |agent| {
        agent.status = AgentStatus::Done;
        agent.task = Some("Stopped, nothing was posted".to_string());
        agent.ended_at = Some(now);
    });
    cancelled.status = RunStatus::Cancelled;
    cancelled.ended_at = Some(now);
    cancelled
}

fn decided(state: &OpsState, decision: ApprovalDecision, now: f64) -> OpsState {
    let pending = pending_approvals_of(&state.run);
    let Some(first) = pending.first() else {
        return state.clone();
    };
    if state.is_stopped {
        return state.clone();
    }
    let resolution = RunEvent::ApprovalResolved {
        id: first.id.clone(),
        decision,
        scope: None,
    };
    let resolved = reduce_run(state.run.clone(), resolution, now);
    if decision == ApprovalDecision::Approved {
        return OpsState {
            run: resumed(resolved),
            ..state.clone()
        };
    }
    OpsState {
        run: stopped(resolved, now),
        is_stopped: true,
        ..state.clone()
    }
}

fn apply_at(state: &OpsState, action: &OpsAction, now: f64) -> OpsState {
    match action {
        OpsAction::Events(events) => {
            if state.is_stopped {
                return state.clone();
            }
            let run = applied_events(&state.run, events, now);
            OpsState {
                run,
                ..state.clone()
            }
        }
        OpsAction::Decided(decision) => decided(state, *decision, now),
        OpsAction::Focused(id) => OpsState {
            focus_agent_id: id.clone(),
            ..state.clone()
        },
        OpsAction::Scrolled(target) => OpsState {
            scroll_target: *target,
            ..state.clone()
        },
    }
}

fn reducer(state: &OpsState, action: &OpsAction) -> OpsState {
    apply_at(state, action, now_ms())
}

fn has_decided(state: &OpsState) -> bool {
    if state.is_stopped {
        return true;
    }
    pending_approvals_of(&state.run).is_empty()
}

fn events(after: f64, list: Vec<RunEvent>) -> Step {
    SessionStep::new(after, OpsAction::Events(list))
}

/// A patch without a task keeps the one the agent had.
fn agent_status(id: AgentId, status: AgentStatus, task: Option<&str>) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        task: task.map(str::to_string),
        ..RunAgentPatch::default()
    };
    let id = id.value().to_string();
    RunEvent::AgentUpdated { id, patch }
}

fn agent_running(id: AgentId) -> RunEvent {
    let task = agent_task_of(id);
    agent_status(id, AgentStatus::Running, Some(task))
}

fn agent_spent(id: AgentId, cost_usd: f64) -> RunEvent {
    let patch = RunAgentPatch {
        cost_usd: Some(cost_usd),
        ..RunAgentPatch::default()
    };
    let id = id.value().to_string();
    RunEvent::AgentUpdated { id, patch }
}

fn step_status(id: StepId, status: StepStatus) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    };
    let id = id.value().to_string();
    RunEvent::StepUpdated { id, patch }
}

fn call_status(id: &str, status: CallStatus) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(status),
        ..ToolCallPatch::default()
    };
    let id = id.to_string();
    RunEvent::CallUpdated { id, patch }
}

fn usage(input_tokens: f64, output_tokens: f64, cost_usd: f64) -> RunEvent {
    let context_tokens = input_tokens + output_tokens;
    let added = AddedUsage {
        input_tokens: Some(input_tokens),
        output_tokens: Some(output_tokens),
        cost_usd: Some(cost_usd),
        context_tokens: Some(context_tokens),
    };
    RunEvent::UsageAdded(added)
}

fn start_call(id: &str) -> RunEvent {
    let seed = call_seed_of(id);
    let call = ToolCall {
        id: id.to_string(),
        tool: seed.tool_id.value().to_string(),
        label: seed.label.to_string(),
        status: CallStatus::Running,
        agent_id: Some(seed.agent_id.value().to_string()),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn finish_call(id: &str) -> Vec<RunEvent> {
    let seed = call_seed_of(id);
    let spent = agent_cost_after(id);
    vec![
        call_status(id, CallStatus::Done),
        usage(seed.input_tokens, seed.output_tokens, seed.cost_usd),
        agent_spent(seed.agent_id, spent),
    ]
}

/// The last call of a step ends, then the step, then its agent.
fn wrapped_up(call: &str, step: StepId, agent: AgentId) -> Vec<RunEvent> {
    let mut list = finish_call(call);
    list.push(step_status(step, StepStatus::Done));
    list.push(agent_status(agent, AgentStatus::Done, None));
    list
}

/// A step starts, with its agent and its first call.
fn started(step: StepId, agent: AgentId, call: &str) -> Vec<RunEvent> {
    vec![
        step_status(step, StepStatus::Running),
        agent_running(agent),
        start_call(call),
    ]
}

fn demo_scroll(after: f64, target: ScrollTarget) -> Step {
    SessionStep::new(after, OpsAction::Scrolled(target)).by(StepBy::Demo)
}

fn demo_focus(after: f64, id: Option<AgentId>, press: &'static str) -> Step {
    let id = id.map(|id| id.value().to_string());
    SessionStep::new(after, OpsAction::Focused(id))
        .by(StepBy::Demo)
        .press(press)
}

fn planned() -> Vec<RunEvent> {
    vec![
        RunEvent::PlanSet(plan_steps()),
        agent_running(AgentId::Coordinator),
        usage(
            PLAN_USAGE.input_tokens,
            PLAN_USAGE.output_tokens,
            PLAN_USAGE.cost_usd,
        ),
        agent_spent(AgentId::Coordinator, PLAN_USAGE.cost_usd),
    ]
}

fn collecting() -> Vec<RunEvent> {
    vec![
        agent_status(
            AgentId::Coordinator,
            AgentStatus::Idle,
            Some("Waiting for the workers"),
        ),
        step_status(StepId::Collect, StepStatus::Running),
        agent_running(AgentId::Collector),
        start_call("c1"),
        start_call("c2"),
    ]
}

fn asking() -> Vec<RunEvent> {
    vec![
        step_status(StepId::Post, StepStatus::Running),
        agent_status(
            AgentId::Coordinator,
            AgentStatus::Running,
            Some(POSTING_TASK),
        ),
        start_call(POSTING_CALL),
        call_status(POSTING_CALL, CallStatus::Waiting),
        RunEvent::ApprovalRequested(journal_request()),
        agent_status(
            AgentId::Coordinator,
            AgentStatus::Waiting,
            Some(POSTING_TASK),
        ),
    ]
}

fn finished() -> Vec<RunEvent> {
    let mut list = wrapped_up(POSTING_CALL, StepId::Post, AgentId::Coordinator);
    list.push(RunEvent::RunFinished(RunOutcome::Done));
    list
}

fn opening() -> Vec<Step> {
    vec![
        events(1000.0, vec![RunEvent::RunStarted { title: None }]),
        events(600.0, planned()),
        events(1000.0, collecting()),
        events(1100.0, vec![start_call("c3")]),
        events(1400.0, finish_call("c1")),
        events(900.0, finish_call("c2")),
        events(
            1000.0,
            wrapped_up("c3", StepId::Collect, AgentId::Collector),
        ),
        events(500.0, started(StepId::Match, AgentId::Matcher, "c4")),
        demo_scroll(700.0, ScrollTarget::Fleet),
        demo_focus(1100.0, Some(AgentId::Matcher), "fleet-matcher"),
        demo_focus(1500.0, None, "fleet-matcher"),
        demo_scroll(900.0, ScrollTarget::Top),
        events(300.0, wrapped_up("c4", StepId::Match, AgentId::Matcher)),
        events(500.0, started(StepId::Draft, AgentId::Writer, "c5")),
        events(3000.0, wrapped_up("c5", StepId::Draft, AgentId::Writer)),
        events(500.0, started(StepId::Review, AgentId::Reviewer, "c6")),
        events(2200.0, wrapped_up("c6", StepId::Review, AgentId::Reviewer)),
        events(600.0, asking()),
    ]
}

fn closing() -> Vec<Step> {
    let allow = SessionStep::new(
        DEMO_DECIDES_AFTER_MS,
        OpsAction::Decided(ApprovalDecision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided);
    vec![allow, events(2200.0, finished())]
}

fn script() -> Vec<Step> {
    let mut steps = opening();
    steps.extend(closing());
    steps
}

/// Under reduced motion the run waits on its request: every step before it
/// is done, the command to post shows.
fn resting() -> OpsState {
    let start = loaded_at();
    let asked = resting_of(initial(), &opening(), |state, action, since_start| {
        apply_at(state, action, start + since_start)
    });
    OpsState {
        focus_agent_id: None,
        scroll_target: ScrollTarget::Top,
        ..asked
    }
}

/// The operations page's session.
pub fn session() -> SessionConfig<OpsState, OpsAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
