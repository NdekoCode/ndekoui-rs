use crate::components::lib::agent_run::{
    AgentStatus, RunAgent, RunSnapshot, RunStatus, StepStatus, ToolCall,
};

use super::data::{AgentId, LEAD, plan_seed_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneId {
    Queued,
    Running,
    Needs,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardTask {
    pub id: String,
    pub title: String,
    pub owner_id: AgentId,
    pub lane: LaneId,
    pub status: StepStatus,
}

pub fn agent_of<'a>(run: &'a RunSnapshot, id: &str) -> Option<&'a RunAgent> {
    run.agents.iter().find(|agent| agent.id == id)
}

/// A copy of the agent `id` in `run`. Every agent of the run is seeded,
/// so a missing one only reads as empty.
pub fn agent_copy_of(run: &RunSnapshot, id: AgentId) -> RunAgent {
    let found = agent_of(run, id.value());
    found.cloned().unwrap_or_default()
}

fn is_of_agent(call: &ToolCall, agent_id: &str) -> bool {
    call.agent_id.as_deref() == Some(agent_id)
}

pub fn calls_of_agent<'a>(run: &'a RunSnapshot, agent_id: &str) -> Vec<&'a ToolCall> {
    let calls = run.calls.iter().filter(|call| is_of_agent(call, agent_id));
    calls.collect()
}

fn lane_of(status: StepStatus, is_owner_waiting: bool) -> LaneId {
    if status == StepStatus::Upcoming {
        return LaneId::Queued;
    }
    if status == StepStatus::Running {
        if is_owner_waiting {
            return LaneId::Needs;
        }
        return LaneId::Running;
    }
    LaneId::Done
}

/// Whether the agent `id` waits on a person in `run`.
pub fn is_agent_waiting(run: &RunSnapshot, id: &str) -> bool {
    let owner = agent_of(run, id);
    owner.is_some_and(|owner| owner.status == AgentStatus::Waiting)
}

pub fn board_of(run: &RunSnapshot) -> Vec<BoardTask> {
    let tasks = run.plan.iter().map(|step| {
        let owner_id = plan_seed_of(&step.id).owner_id;
        let is_owner_waiting = is_agent_waiting(run, owner_id.value());
        let lane = lane_of(step.status, is_owner_waiting);
        BoardTask {
            id: step.id.clone(),
            title: step.title.clone(),
            owner_id,
            lane,
            status: step.status,
        }
    });
    tasks.collect()
}

pub fn placement_of(tasks: &[BoardTask]) -> String {
    let places = tasks
        .iter()
        .map(|task| format!("{}:{:?}", task.id, task.lane));
    let places: Vec<String> = places.collect();
    places.join(" ")
}

fn started_at_of(agent: &RunAgent) -> f64 {
    agent.started_at.unwrap_or(0.0)
}

/// Whether `agent` started after `current`, or nothing is kept yet.
fn starts_after(agent: &RunAgent, current: Option<&RunAgent>) -> bool {
    let Some(current) = current else {
        return true;
    };
    started_at_of(agent) > started_at_of(current)
}

/// The agent with `status` that started last: the first of them when
/// several started together.
fn latest_with(run: &RunSnapshot, status: AgentStatus) -> Option<&RunAgent> {
    let mut latest: Option<&RunAgent> = None;
    for agent in &run.agents {
        if agent.status != status {
            continue;
        }
        let is_later = starts_after(agent, latest);
        if is_later {
            latest = Some(agent);
        }
    }
    latest
}

/// The agent the monitor follows: the one a person picked, else the one
/// that waits on a person, else the one that started last among those at
/// work, else the one that finished last.
pub fn monitored_agent_of<'a>(
    run: &'a RunSnapshot,
    focus_id: Option<&str>,
) -> Option<&'a RunAgent> {
    if let Some(focus_id) = focus_id {
        return agent_of(run, focus_id);
    }
    let waiting = run
        .agents
        .iter()
        .find(|agent| agent.status == AgentStatus::Waiting);
    if waiting.is_some() {
        return waiting;
    }
    let latest_working = latest_with(run, AgentStatus::Running);
    if latest_working.is_some() {
        return latest_working;
    }
    let last_finished = latest_with(run, AgentStatus::Done);
    if last_finished.is_some() {
        return last_finished;
    }
    agent_of(run, LEAD.value())
}

/// The latest moment the run has recorded. A clock never reads earlier
/// than it.
fn latest_stamp_of(run: &RunSnapshot) -> f64 {
    let mut stamps = vec![run.started_at, run.ended_at];
    for agent in &run.agents {
        stamps.push(agent.started_at);
        stamps.push(agent.ended_at);
    }
    for step in &run.plan {
        stamps.push(step.started_at);
        stamps.push(step.ended_at);
    }
    for call in &run.calls {
        stamps.push(call.started_at);
        stamps.push(call.ended_at);
    }
    for approval in &run.approvals {
        stamps.push(approval.requested_at);
        stamps.push(approval.resolved_at);
    }
    let known = stamps.into_iter().flatten();
    known.fold(0.0, f64::max)
}

/// What time it is for a run: the clock of the page, but never before
/// what the run already recorded.
pub fn run_now_of(run: &RunSnapshot, now: f64) -> f64 {
    let latest = latest_stamp_of(run);
    now.max(latest)
}

pub fn is_run_live(run: &RunSnapshot) -> bool {
    let is_running = run.status == RunStatus::Running;
    let is_waiting = run.status == RunStatus::Waiting;
    is_running || is_waiting
}
