use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::agent_run::{CallStatus, Timespan};
use crate::components::ui::morph_button::MorphState;

use super::data::{CHECK_COUNT, CheckId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IssueStatus {
    Planned,
    Progress,
    Review,
    Merged,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    Pending,
    Approved,
    Changes,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlanDecision {
    Approved,
    Changes,
}

/// A check of the pull request: where it stands, which run it is on, and
/// when that run started and ended.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Check {
    pub status: CallStatus,
    pub attempt: u32,
    pub span: Timespan,
}

/// The checks in the order of `CHECKS`.
pub type Checks = [Check; CHECK_COUNT];

#[derive(Clone, PartialEq)]
pub struct TaskState {
    pub status: IssueStatus,
    /// The ids of the activity entries, oldest first.
    pub events: Vec<&'static str>,
    pub plan: PlanStatus,
    /// None until the pull request opens.
    pub checks: Option<Checks>,
    pub merge: MorphState,
    pub is_branch_deleted: bool,
}

#[derive(Clone)]
pub enum TaskAction {
    Event(&'static str),
    Status(IssueStatus),
    PlanDecided(PlanDecision),
    ChecksStarted,
    Check(CheckId, CallStatus),
    Rerun(CheckId),
    Merge,
    Merged,
    Branch(bool),
    Work(Vec<TaskAction>),
}

type Step = SessionStep<TaskState, TaskAction>;

pub fn initial() -> TaskState {
    TaskState {
        status: IssueStatus::Planned,
        events: Vec::new(),
        plan: PlanStatus::Pending,
        checks: None,
        merge: MorphState::Idle,
        is_branch_deleted: false,
    }
}

fn has_passed(check: &Check) -> bool {
    check.status == CallStatus::Done
}

pub fn all_checks_passed(checks: &Option<Checks>) -> bool {
    let Some(checks) = checks else {
        return false;
    };
    checks.iter().all(has_passed)
}

pub fn passed_count_of(checks: &Option<Checks>) -> usize {
    let Some(checks) = checks else {
        return 0;
    };
    checks.iter().filter(|check| has_passed(check)).count()
}

/// The check `id` of `checks`, or a check that has not started once the
/// checks are gone.
pub fn check_at(checks: &Option<Checks>, id: CheckId) -> Check {
    let Some(checks) = checks else {
        return Check::default();
    };
    checks[id.slot()]
}

fn with_event(state: &TaskState, id: &'static str) -> Vec<&'static str> {
    let mut events = state.events.clone();
    events.push(id);
    events
}

fn plan_decided(state: &TaskState, decision: PlanDecision) -> TaskState {
    if state.plan != PlanStatus::Pending {
        return state.clone();
    }
    if decision == PlanDecision::Changes {
        return TaskState {
            plan: PlanStatus::Changes,
            events: with_event(state, "changes"),
            ..state.clone()
        };
    }
    TaskState {
        plan: PlanStatus::Approved,
        status: IssueStatus::Progress,
        events: with_event(state, "approved"),
        ..state.clone()
    }
}

fn running_check(now: f64, attempt: u32) -> Check {
    Check {
        status: CallStatus::Running,
        attempt,
        span: Timespan {
            started_at: Some(now),
            ended_at: None,
        },
    }
}

fn check_updated(state: &TaskState, id: CheckId, status: CallStatus, now: f64) -> TaskState {
    let Some(mut checks) = state.checks else {
        return state.clone();
    };
    let slot = id.slot();
    checks[slot].status = status;
    checks[slot].span.ended_at = Some(now);
    TaskState {
        checks: Some(checks),
        ..state.clone()
    }
}

fn rerun(state: &TaskState, id: CheckId, now: f64) -> TaskState {
    let Some(mut checks) = state.checks else {
        return state.clone();
    };
    let slot = id.slot();
    let attempt = checks[slot].attempt + 1;
    checks[slot] = running_check(now, attempt);
    TaskState {
        checks: Some(checks),
        ..state.clone()
    }
}

fn merge(state: &TaskState) -> TaskState {
    let has_passed_all = all_checks_passed(&state.checks);
    let is_idle = state.merge == MorphState::Idle;
    let can_merge = has_passed_all && is_idle;
    if !can_merge {
        return state.clone();
    }
    TaskState {
        merge: MorphState::Busy,
        ..state.clone()
    }
}

fn merged(state: &TaskState) -> TaskState {
    if state.merge != MorphState::Busy {
        return state.clone();
    }
    TaskState {
        merge: MorphState::Done,
        status: IssueStatus::Merged,
        events: with_event(state, "merged"),
        ..state.clone()
    }
}

fn branch_changed(state: &TaskState, is_deleted: bool) -> TaskState {
    if is_deleted {
        return TaskState {
            is_branch_deleted: true,
            ..state.clone()
        };
    }
    TaskState {
        is_branch_deleted: false,
        events: with_event(state, "restored"),
        ..state.clone()
    }
}

/// The agent only works once a person has approved its plan.
fn work(state: &TaskState, actions: &[TaskAction], now: f64) -> TaskState {
    if state.plan != PlanStatus::Approved {
        return state.clone();
    }
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn checks_started(state: &TaskState, now: f64) -> TaskState {
    let first_run = running_check(now, 1);
    TaskState {
        checks: Some([first_run; CHECK_COUNT]),
        ..state.clone()
    }
}

fn apply_at(state: &TaskState, action: &TaskAction, now: f64) -> TaskState {
    match action {
        TaskAction::Event(id) => TaskState {
            events: with_event(state, id),
            ..state.clone()
        },
        TaskAction::Status(status) => TaskState {
            status: *status,
            ..state.clone()
        },
        TaskAction::PlanDecided(decision) => plan_decided(state, *decision),
        TaskAction::ChecksStarted => checks_started(state, now),
        TaskAction::Check(id, status) => check_updated(state, *id, *status, now),
        TaskAction::Rerun(id) => rerun(state, *id, now),
        TaskAction::Merge => merge(state),
        TaskAction::Merged => merged(state),
        TaskAction::Branch(is_deleted) => branch_changed(state, *is_deleted),
        TaskAction::Work(actions) => work(state, actions, now),
    }
}

pub fn reducer(state: &TaskState, action: &TaskAction) -> TaskState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn work_step(after: f64, actions: Vec<TaskAction>) -> Step {
    SessionStep::new(after, TaskAction::Work(actions))
}

fn has_decided_plan(state: &TaskState) -> bool {
    state.plan != PlanStatus::Pending
}

fn has_pressed_merge(state: &TaskState) -> bool {
    state.merge != MorphState::Idle
}

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

pub fn script() -> Vec<Step> {
    let approve = TaskAction::PlanDecided(PlanDecision::Approved);
    vec![
        SessionStep::new(1100.0, TaskAction::Event("plan")),
        SessionStep::new(DECIDE_AFTER_MS, approve)
            .by(StepBy::Person)
            .press("approve")
            .answered_when(has_decided_plan),
        work_step(1500.0, vec![TaskAction::Event("commit1")]),
        work_step(1300.0, vec![TaskAction::Event("commit2")]),
        work_step(
            1200.0,
            vec![
                TaskAction::Event("pr"),
                TaskAction::Status(IssueStatus::Review),
                TaskAction::ChecksStarted,
            ],
        ),
        work_step(
            1200.0,
            vec![TaskAction::Check(CheckId::Lint, CallStatus::Done)],
        ),
        work_step(
            700.0,
            vec![TaskAction::Check(CheckId::Build, CallStatus::Done)],
        ),
        work_step(
            700.0,
            vec![
                TaskAction::Check(CheckId::Tests, CallStatus::Failed),
                TaskAction::Event("failed"),
            ],
        ),
        work_step(
            1700.0,
            vec![
                TaskAction::Event("commit3"),
                TaskAction::Rerun(CheckId::Tests),
            ],
        ),
        work_step(
            1900.0,
            vec![TaskAction::Check(CheckId::Tests, CallStatus::Done)],
        ),
        SessionStep::new(DECIDE_AFTER_MS, TaskAction::Merge)
            .by(StepBy::Person)
            .press("merge")
            .answered_when(has_pressed_merge),
        SessionStep::new(1100.0, TaskAction::Merged),
        work_step(
            800.0,
            vec![TaskAction::Event("branch"), TaskAction::Branch(true)],
        ),
    ]
}

/// The clock the resting state is played on, so its durations read the
/// same each time.
const RESTING_START_MS: f64 = 1000.0;

/// Under reduced motion the whole script has played: merged, the branch
/// deleted.
pub fn resting() -> TaskState {
    let mut state = initial();
    let mut now = RESTING_START_MS;
    for step in script() {
        now += step.after;
        state = apply_at(&state, &step.action, now);
    }
    state
}

pub const LOOP_AFTER_MS: f64 = 3800.0;
