use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::ui::morph_button::MorphState;

use super::data::{CASE_COUNT, CASES, EvalCase, FIRST_REGRESSION, Outcome, SECOND_REGRESSION};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Idle,
    Running,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accepted,
    Blocked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Failing,
    Regressions,
}

impl Filter {
    /// The value its segment gives it.
    pub const fn value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Failing => "failing",
            Self::Regressions => "regressions",
        }
    }
}

/// The filter a segment's value names.
pub fn filter_of(value: &str) -> Filter {
    if value == Filter::Failing.value() {
        return Filter::Failing;
    }
    if value == Filter::Regressions.value() {
        return Filter::Regressions;
    }
    Filter::All
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellStatus {
    NotRun,
    Queued,
    Running,
    Pass,
    Fail,
    Flaky,
}

/// The cell of a result the grader gave.
pub const fn outcome_status_of(outcome: Outcome) -> CellStatus {
    match outcome {
        Outcome::Pass => CellStatus::Pass,
        Outcome::Fail => CellStatus::Fail,
        Outcome::Flaky => CellStatus::Flaky,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvalState {
    pub phase: RunPhase,
    /// How many cases the candidate has finished, in the order of the list.
    pub landed: usize,
    pub filter: Filter,
    pub open_id: Option<&'static str>,
    /// The verdict on each case, ordered as `CASES`.
    verdicts: [Option<Verdict>; CASE_COUNT],
    pub ship: MorphState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalAction {
    Run,
    Landed,
    Filter(Filter),
    Opened(&'static str),
    Closed,
    Verdict(&'static str, Verdict),
    Ship,
    Shipped,
}

type Step = SessionStep<EvalState, EvalAction>;

/// How many cases run at the same time.
const CONCURRENCY: usize = 2;

const INITIAL: EvalState = EvalState {
    phase: RunPhase::Idle,
    landed: 0,
    filter: Filter::All,
    open_id: None,
    verdicts: [None; CASE_COUNT],
    ship: MorphState::Idle,
};

/// Where the case `id` sits in `CASES`, past the end for an unknown id.
fn index_of_case(id: &str) -> usize {
    let found = CASES.iter().position(|candidate| candidate.id == id);
    found.unwrap_or(CASE_COUNT)
}

pub fn verdict_of(state: &EvalState, id: &str) -> Option<Verdict> {
    let index = index_of_case(id);
    let verdict = state.verdicts.get(index)?;
    *verdict
}

/// A change a person accepted counts as a pass: the expected answer follows
/// the new reply.
pub fn candidate_status_of(state: &EvalState, id: &str) -> CellStatus {
    if state.phase == RunPhase::Idle {
        return CellStatus::NotRun;
    }
    let index = index_of_case(id);
    if index < state.landed {
        if verdict_of(state, id) == Some(Verdict::Accepted) {
            return CellStatus::Pass;
        }
        let outcome = CASES[index].candidate.outcome;
        return outcome_status_of(outcome);
    }
    let is_running = index < state.landed + CONCURRENCY;
    if is_running {
        return CellStatus::Running;
    }
    CellStatus::Queued
}

fn is_regression_case(entry: &EvalCase) -> bool {
    let passed_before = entry.production.outcome == Outcome::Pass;
    let fails_now = entry.candidate.outcome == Outcome::Fail;
    passed_before && fails_now
}

pub fn is_regression(state: &EvalState, id: &str) -> bool {
    let index = index_of_case(id);
    let Some(entry) = CASES.get(index) else {
        return false;
    };
    let has_landed = index < state.landed;
    has_landed && is_regression_case(entry)
}

fn regressions_of(state: &EvalState) -> Vec<&'static EvalCase> {
    let regressions = CASES.iter().filter(|entry| is_regression(state, entry.id));
    regressions.collect()
}

pub fn undecided_count_of(state: &EvalState) -> usize {
    let regressions = regressions_of(state);
    let undecided = regressions.iter();
    let undecided = undecided.filter(|entry| verdict_of(state, entry.id).is_none());
    undecided.count()
}

pub fn blocked_count_of(state: &EvalState) -> usize {
    let regressions = regressions_of(state);
    let blocked = regressions.iter();
    let blocked = blocked.filter(|entry| verdict_of(state, entry.id) == Some(Verdict::Blocked));
    blocked.count()
}

pub fn can_ship(state: &EvalState) -> bool {
    let is_done = state.phase == RunPhase::Done;
    let undecided = undecided_count_of(state);
    let blocked = blocked_count_of(state);
    let is_clear = undecided + blocked == 0;
    is_done && is_clear
}

fn is_failing(state: &EvalState, entry: &EvalCase) -> bool {
    let status = candidate_status_of(state, entry.id);
    let candidate_fails = matches!(status, CellStatus::Fail | CellStatus::Flaky);
    let production_fails = entry.production.outcome == Outcome::Fail;
    candidate_fails || production_fails
}

pub fn matches_filter(state: &EvalState, entry: &EvalCase) -> bool {
    match state.filter {
        Filter::Failing => is_failing(state, entry),
        Filter::Regressions => is_regression(state, entry.id),
        Filter::All => true,
    }
}

fn pass_count_of(statuses: &[CellStatus]) -> usize {
    let passes = statuses
        .iter()
        .filter(|status| **status == CellStatus::Pass);
    passes.count()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassRate {
    pub passed: usize,
    pub total: usize,
    pub percent: u32,
}

fn rate_of(passed: usize, total: usize) -> PassRate {
    if total == 0 {
        return PassRate {
            passed,
            total,
            percent: 0,
        };
    }
    let passed_count = passed as f64;
    let total_count = total as f64;
    let share = passed_count / total_count;
    let hundredths = share * 100.0;
    let percent = hundredths.round() as u32;
    PassRate {
        passed,
        total,
        percent,
    }
}

pub fn production_rate() -> PassRate {
    let statuses = CASES.iter();
    let statuses = statuses.map(|entry| outcome_status_of(entry.production.outcome));
    let statuses: Vec<CellStatus> = statuses.collect();
    let passed = pass_count_of(&statuses);
    rate_of(passed, CASE_COUNT)
}

/// Counted over the cases run so far, so the figure is a pass rate at every
/// moment of the run.
pub fn candidate_rate_of(state: &EvalState) -> PassRate {
    let landed = &CASES[..state.landed];
    let statuses = landed.iter();
    let statuses = statuses.map(|entry| candidate_status_of(state, entry.id));
    let statuses: Vec<CellStatus> = statuses.collect();
    let passed = pass_count_of(&statuses);
    rate_of(passed, landed.len())
}

fn run(state: &EvalState) -> EvalState {
    if state.phase != RunPhase::Idle {
        return *state;
    }
    EvalState {
        phase: RunPhase::Running,
        ..*state
    }
}

fn landed(state: &EvalState) -> EvalState {
    if state.phase != RunPhase::Running {
        return *state;
    }
    let count = state.landed + 1;
    if count < CASE_COUNT {
        return EvalState {
            landed: count,
            ..*state
        };
    }
    EvalState {
        landed: count,
        phase: RunPhase::Done,
        ..*state
    }
}

fn opened(state: &EvalState, id: &'static str) -> EvalState {
    if state.open_id == Some(id) {
        return EvalState {
            open_id: None,
            ..*state
        };
    }
    EvalState {
        open_id: Some(id),
        ..*state
    }
}

fn decided(state: &EvalState, id: &str, next: Verdict) -> EvalState {
    let is_open_regression = is_regression(state, id);
    let is_unshipped = state.ship == MorphState::Idle;
    let can_decide = is_open_regression && is_unshipped;
    if !can_decide {
        return *state;
    }
    let index = index_of_case(id);
    let mut next_state = *state;
    next_state.verdicts[index] = Some(next);
    next_state
}

fn ship(state: &EvalState) -> EvalState {
    let is_unshipped = state.ship == MorphState::Idle;
    let is_ready = can_ship(state) && is_unshipped;
    if !is_ready {
        return *state;
    }
    EvalState {
        ship: MorphState::Busy,
        ..*state
    }
}

fn shipped(state: &EvalState) -> EvalState {
    if state.ship != MorphState::Busy {
        return *state;
    }
    EvalState {
        ship: MorphState::Done,
        ..*state
    }
}

fn reducer(state: &EvalState, action: &EvalAction) -> EvalState {
    match *action {
        EvalAction::Run => run(state),
        EvalAction::Landed => landed(state),
        EvalAction::Filter(filter) => EvalState { filter, ..*state },
        EvalAction::Opened(id) => opened(state, id),
        EvalAction::Closed => EvalState {
            open_id: None,
            ..*state
        },
        EvalAction::Verdict(id, verdict) => decided(state, id, verdict),
        EvalAction::Ship => ship(state),
        EvalAction::Shipped => shipped(state),
    }
}

fn has_started(state: &EvalState) -> bool {
    state.phase != RunPhase::Idle
}

fn has_verdict_on(state: &EvalState, id: &str) -> bool {
    verdict_of(state, id).is_some()
}

fn has_pressed_ship(state: &EvalState) -> bool {
    state.ship != MorphState::Idle
}

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

const LAND_EVERY_MS: f64 = 340.0;

const LOOP_AFTER_MS: f64 = 3800.0;

/// The presses on the rows of the two regressions: `case-` and their id.
const FIRST_ROW_PRESS: &str = "case-double-charge";
const SECOND_ROW_PRESS: &str = "case-gift-card";

fn landings() -> Vec<Step> {
    let landings = CASES.iter();
    let landings = landings.map(|_| SessionStep::new(LAND_EVERY_MS, EvalAction::Landed));
    landings.collect()
}

fn run_step() -> Step {
    SessionStep::new(1400.0, EvalAction::Run)
        .by(StepBy::Person)
        .press("run")
        .answered_when(has_started)
}

fn script() -> Vec<Step> {
    let mut steps = vec![run_step()];
    steps.extend(landings());
    steps.extend([
        SessionStep::new(1200.0, EvalAction::Filter(Filter::Regressions)).by(StepBy::Demo),
        SessionStep::new(1100.0, EvalAction::Opened(FIRST_REGRESSION))
            .by(StepBy::Demo)
            .press(FIRST_ROW_PRESS),
        SessionStep::new(
            DECIDE_AFTER_MS,
            EvalAction::Verdict(FIRST_REGRESSION, Verdict::Accepted),
        )
        .by(StepBy::Person)
        .press("accept")
        .answered_when(|state: &EvalState| has_verdict_on(state, FIRST_REGRESSION)),
        SessionStep::new(1200.0, EvalAction::Opened(SECOND_REGRESSION))
            .by(StepBy::Demo)
            .press(SECOND_ROW_PRESS),
        SessionStep::new(
            DECIDE_AFTER_MS,
            EvalAction::Verdict(SECOND_REGRESSION, Verdict::Accepted),
        )
        .by(StepBy::Person)
        .press("accept")
        .answered_when(|state: &EvalState| has_verdict_on(state, SECOND_REGRESSION)),
        SessionStep::new(DECIDE_AFTER_MS, EvalAction::Ship)
            .by(StepBy::Person)
            .press("ship")
            .answered_when(has_pressed_ship),
        SessionStep::new(1300.0, EvalAction::Shipped),
    ]);
    steps
}

/// Under reduced motion the run is over and the first regression is open,
/// still to decide.
fn resting() -> EvalState {
    let mut state = reducer(&INITIAL, &run_step().action);
    for step in landings() {
        state = reducer(&state, &step.action);
    }
    reducer(&state, &EvalAction::Opened(FIRST_REGRESSION))
}

/// The evals' session.
pub fn session() -> SessionConfig<EvalState, EvalAction> {
    SessionConfig::new(reducer, INITIAL, resting(), script(), LOOP_AFTER_MS)
}
