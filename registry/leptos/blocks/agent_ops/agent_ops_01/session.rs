use std::sync::OnceLock;

use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::{AgentStatus, Timespan};

use super::data::{
    AGENT_COUNT, AgentId, ApprovalId, MODEL_COUNT, MODELS, ModelId, PeriodId, agent_of,
    approval_of, main_agents, period_base_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AgentLive {
    pub status: AgentStatus,
    pub task: &'static str,
    pub cost_usd: f64,
    pub timespan: Timespan,
    /// The trace a person leaves on the row after an approval is handled.
    pub decision: Option<Decision>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OverviewState {
    pub period: PeriodId,
    /// Requests that wait on a person, oldest first.
    pub pending: Vec<ApprovalId>,
    /// Each agent, ordered as `AGENTS`.
    pub agents: [AgentLive; AGENT_COUNT],
    /// The main agent whose sub-agents are unfolded.
    pub open_id: Option<AgentId>,
    finished_runs: u32,
    failed_runs: u32,
    /// What each model spent in this session, ordered as `MODELS`.
    session_spend_usd: [f64; MODEL_COUNT],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OverviewAction {
    Period(PeriodId),
    Toggled(AgentId),
    Spent(AgentId, f64),
    Told(AgentId, &'static str),
    Finished(AgentId, &'static str, f64),
    Failed(AgentId, &'static str),
    Asked(ApprovalId),
    Decided(ApprovalId, Decision),
    Batch(&'static [OverviewAction]),
}

type Step = SessionStep<OverviewState, OverviewAction>;

const MINUTE_MS: f64 = 60_000.0;

/// When the page loaded: the agents' clocks are set from it.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn since(minutes: f64) -> f64 {
    let back = minutes * MINUTE_MS;
    loaded_at() - back
}

fn running_since(minutes: f64) -> Timespan {
    Timespan {
        started_at: Some(since(minutes)),
        ended_at: None,
    }
}

fn ran_between(started_minutes: f64, ended_minutes: f64) -> Timespan {
    Timespan {
        started_at: Some(since(started_minutes)),
        ended_at: Some(since(ended_minutes)),
    }
}

fn live(status: AgentStatus, task: &'static str, cost_usd: f64, timespan: Timespan) -> AgentLive {
    AgentLive {
        status,
        task,
        cost_usd,
        timespan,
        decision: None,
    }
}

fn initial() -> OverviewState {
    let waiting_task = approval_of(ApprovalId::SendPolicy).waiting_task;
    OverviewState {
        period: PeriodId::Today,
        pending: vec![ApprovalId::SendPolicy],
        open_id: None,
        finished_runs: 0,
        failed_runs: 0,
        session_spend_usd: [0.0; MODEL_COUNT],
        agents: [
            live(
                AgentStatus::Done,
                "Planned the autumn catalogue in 6 steps",
                0.884,
                ran_between(26.0, 3.0),
            ),
            live(
                AgentStatus::Running,
                "Comparing courier prices for parcels under 2 kg",
                0.412,
                running_since(12.0),
            ),
            live(
                AgentStatus::Running,
                "Reading 4 courier rate cards",
                0.061,
                running_since(3.0),
            ),
            live(
                AgentStatus::Running,
                "Writing product notes for 14 new titles",
                0.188,
                running_since(4.0),
            ),
            live(
                AgentStatus::Waiting,
                waiting_task,
                0.356,
                running_since(7.0),
            ),
            live(
                AgentStatus::Running,
                "Fixing the checkout rounding error",
                1.204,
                running_since(21.0),
            ),
            live(
                AgentStatus::Running,
                "Running 41 checkout tests",
                0.092,
                running_since(2.0),
            ),
            live(
                AgentStatus::Done,
                "Found the rounding in the tax step",
                0.047,
                ran_between(15.0, 11.0),
            ),
        ],
    }
}

fn ended(timespan: Timespan, now: f64) -> Timespan {
    Timespan {
        ended_at: Some(now),
        ..timespan
    }
}

fn is_running_in(state: &OverviewState, id: AgentId) -> bool {
    let agent = state.agents[id.index()];
    agent.status == AgentStatus::Running
}

fn patched(
    state: &OverviewState,
    id: AgentId,
    change: impl Fn(AgentLive) -> AgentLive,
) -> OverviewState {
    let slot = id.index();
    let agent = change(state.agents[slot]);
    let mut next = state.clone();
    next.agents[slot] = agent;
    next
}

fn charged(state: &OverviewState, id: AgentId, usd: f64) -> OverviewState {
    let model_slot = agent_of(id).model.index();
    let mut with_spend = state.clone();
    with_spend.session_spend_usd[model_slot] += usd;
    patched(&with_spend, id, |agent| AgentLive {
        cost_usd: agent.cost_usd + usd,
        ..agent
    })
}

fn toggled(state: &OverviewState, id: AgentId) -> OverviewState {
    let mut next = state.clone();
    if state.open_id == Some(id) {
        next.open_id = None;
        return next;
    }
    next.open_id = Some(id);
    next
}

fn told(state: &OverviewState, id: AgentId, task: &'static str) -> OverviewState {
    if !is_running_in(state, id) {
        return state.clone();
    }
    patched(state, id, |agent| AgentLive { task, ..agent })
}

fn finished(
    state: &OverviewState,
    id: AgentId,
    task: &'static str,
    usd: f64,
    now: f64,
) -> OverviewState {
    if !is_running_in(state, id) {
        return state.clone();
    }
    let charge = charged(state, id, usd);
    let mut done = patched(&charge, id, |agent| AgentLive {
        status: AgentStatus::Done,
        task,
        timespan: ended(agent.timespan, now),
        ..agent
    });
    done.finished_runs += 1;
    done
}

fn failed(state: &OverviewState, id: AgentId, task: &'static str, now: f64) -> OverviewState {
    if !is_running_in(state, id) {
        return state.clone();
    }
    let mut stopped = patched(state, id, |agent| AgentLive {
        status: AgentStatus::Failed,
        task,
        timespan: ended(agent.timespan, now),
        ..agent
    });
    stopped.failed_runs += 1;
    stopped
}

fn asked(state: &OverviewState, approval_id: ApprovalId) -> OverviewState {
    let approval = approval_of(approval_id);
    let is_running = is_running_in(state, approval.agent_id);
    let is_already_asked = state.pending.contains(&approval_id);
    let can_ask = is_running && !is_already_asked;
    if !can_ask {
        return state.clone();
    }
    let mut waiting = patched(state, approval.agent_id, |agent| AgentLive {
        status: AgentStatus::Waiting,
        task: approval.waiting_task,
        ..agent
    });
    waiting.pending.push(approval_id);
    waiting
}

fn decided(
    state: &OverviewState,
    approval_id: ApprovalId,
    decision: Decision,
    now: f64,
) -> OverviewState {
    if !state.pending.contains(&approval_id) {
        return state.clone();
    }
    let approval = approval_of(approval_id);
    let mut handled = state.clone();
    handled.pending.retain(|id| *id != approval_id);
    if decision == Decision::Approved {
        return patched(&handled, approval.agent_id, |agent| AgentLive {
            status: AgentStatus::Running,
            task: approval.approved_task,
            decision: Some(decision),
            ..agent
        });
    }
    patched(&handled, approval.agent_id, |agent| AgentLive {
        status: AgentStatus::Idle,
        task: approval.denied_task,
        decision: Some(decision),
        timespan: ended(agent.timespan, now),
        ..agent
    })
}

fn apply_at(state: &OverviewState, action: &OverviewAction, now: f64) -> OverviewState {
    match *action {
        OverviewAction::Period(period) => OverviewState {
            period,
            ..state.clone()
        },
        OverviewAction::Toggled(id) => toggled(state, id),
        OverviewAction::Spent(id, usd) => charged(state, id, usd),
        OverviewAction::Told(id, task) => told(state, id, task),
        OverviewAction::Finished(id, task, usd) => finished(state, id, task, usd, now),
        OverviewAction::Failed(id, task) => failed(state, id, task, now),
        OverviewAction::Asked(approval_id) => asked(state, approval_id),
        OverviewAction::Decided(approval_id, decision) => {
            decided(state, approval_id, decision, now)
        }
        OverviewAction::Batch(actions) => {
            let mut next = state.clone();
            for inner in actions {
                next = apply_at(&next, inner, now);
            }
            next
        }
    }
}

fn reducer(state: &OverviewState, action: &OverviewAction) -> OverviewState {
    apply_at(state, action, now_ms())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Totals {
    pub runs: u32,
    pub waiting: usize,
    pub failed: u32,
    pub spend_usd: f64,
}

pub fn spend_of(state: &OverviewState, model_id: ModelId) -> f64 {
    let slot = model_id.index();
    let base = period_base_of(state.period).spend_usd[slot];
    base + state.session_spend_usd[slot]
}

fn total_spend_of(state: &OverviewState) -> f64 {
    let mut total = 0.0;
    for model in &MODELS {
        total += spend_of(state, model.id);
    }
    total
}

pub fn totals_of(state: &OverviewState) -> Totals {
    let base = period_base_of(state.period);
    Totals {
        runs: base.runs + state.finished_runs,
        waiting: state.pending.len(),
        failed: base.failed + state.failed_runs,
        spend_usd: total_spend_of(state),
    }
}

pub fn running_count_of(state: &OverviewState) -> usize {
    let agents = main_agents();
    let running = agents.iter().filter(|agent| is_running_in(state, agent.id));
    running.count()
}

fn has_decided(state: &OverviewState, approval_id: ApprovalId) -> bool {
    !state.pending.contains(&approval_id)
}

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3600.0;

static FAILED_TESTS: [OverviewAction; 2] = [
    OverviewAction::Failed(
        AgentId::TestRunner,
        "3 of 41 tests failed on currency rounding",
    ),
    OverviewAction::Told(AgentId::Coder, "Reading the 3 failed tests"),
];

fn arrival() -> Vec<Step> {
    vec![
        SessionStep::new(1300.0, OverviewAction::Spent(AgentId::Researcher, 0.021)),
        SessionStep::new(
            1400.0,
            OverviewAction::Finished(AgentId::Writer, "Product notes ready for 14 titles", 0.026),
        ),
        SessionStep::new(1400.0, OverviewAction::Batch(&FAILED_TESTS)),
        SessionStep::new(1500.0, OverviewAction::Asked(ApprovalId::RunMigration)),
    ]
}

fn script() -> Vec<Step> {
    let approve_send = SessionStep::new(
        DECIDE_AFTER_MS,
        OverviewAction::Decided(ApprovalId::SendPolicy, Decision::Approved),
    )
    .by(StepBy::Person)
    .press("approve-send-policy")
    .answered_when(|state: &OverviewState| has_decided(state, ApprovalId::SendPolicy));
    let open_coder = SessionStep::new(1300.0, OverviewAction::Toggled(AgentId::Coder))
        .by(StepBy::Demo)
        .press("toggle-coder");
    let approve_migration = SessionStep::new(
        DECIDE_AFTER_MS,
        OverviewAction::Decided(ApprovalId::RunMigration, Decision::Approved),
    )
    .by(StepBy::Person)
    .press("approve-run-migration")
    .answered_when(|state: &OverviewState| has_decided(state, ApprovalId::RunMigration));
    let mut steps = arrival();
    steps.extend([
        approve_send,
        open_coder,
        approve_migration,
        SessionStep::new(
            1600.0,
            OverviewAction::Finished(
                AgentId::Reviewer,
                "Sent the refund policy update to 212 customers",
                0.018,
            ),
        ),
        SessionStep::new(1500.0, OverviewAction::Period(PeriodId::Week)).by(StepBy::Demo),
        SessionStep::new(
            1700.0,
            OverviewAction::Finished(
                AgentId::RateReader,
                "Read 4 rate cards, 2 prices changed",
                0.031,
            ),
        ),
    ]);
    steps
}

/// Under reduced motion both requests still wait, so the list and its
/// buttons can be read.
fn resting() -> OverviewState {
    let mut state = initial();
    let mut now = loaded_at();
    for step in arrival() {
        now += step.after;
        state = apply_at(&state, &step.action, now);
    }
    apply_at(&state, &OverviewAction::Toggled(AgentId::Coder), now)
}

/// The overview's session.
pub fn session() -> SessionConfig<OverviewState, OverviewAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
