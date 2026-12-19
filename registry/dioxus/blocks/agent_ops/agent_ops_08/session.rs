use std::sync::OnceLock;

use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{AgentId, LaneId, TASKS, TaskSeed};

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: &'static str,
    pub agent_id: AgentId,
    pub title: &'static str,
    pub lane: LaneId,
    pub cost_usd: f64,
    pub started_at: f64,
    pub ended_at: Option<f64>,
    pub request: &'static str,
    /// What a person asked for when they sent the task back.
    pub note: Option<String>,
    pub was_approved: bool,
    /// Counts the drops: a dropped card lands where it was let go, it does
    /// not travel from its lane.
    pub drops: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastMove {
    pub title: &'static str,
    pub lane: LaneId,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardState {
    /// In the order of the lanes: a task that changes lane goes to the end
    /// of its new one.
    pub tasks: Vec<Task>,
    pub last_move: Option<LastMove>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoardAction {
    Submitted(&'static str, f64),
    Spent(&'static str, f64),
    Approved(&'static str),
    SentBack(&'static str, String),
    Moved(&'static str, LaneId),
    Dropped(&'static str, LaneId),
}

type Step = SessionStep<BoardState, BoardAction>;

const MINUTE_MS: f64 = 60_000.0;

/// When the page loaded: the tasks' clocks are set from it.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn since(minutes: f64) -> f64 {
    let back = minutes * MINUTE_MS;
    loaded_at() - back
}

fn task_of(seed: &TaskSeed) -> Task {
    Task {
        id: seed.id,
        agent_id: seed.agent_id,
        title: seed.title,
        lane: seed.lane,
        cost_usd: seed.cost_usd,
        started_at: since(seed.started_ago),
        ended_at: seed.ended_ago.map(since),
        request: seed.request,
        note: None,
        was_approved: seed.lane == LaneId::Done,
        drops: 0,
    }
}

fn initial() -> BoardState {
    let tasks = TASKS.iter().map(task_of);
    BoardState {
        tasks: tasks.collect(),
        last_move: None,
    }
}

pub fn tasks_in(state: &BoardState, lane: LaneId) -> Vec<Task> {
    let tasks = state.tasks.iter().filter(|task| task.lane == lane);
    tasks.cloned().collect()
}

/// Where every task sits. Cards only measure themselves again when it
/// changes.
pub fn placement_of(state: &BoardState) -> String {
    let places = state
        .tasks
        .iter()
        .map(|task| format!("{}:{}", task.id, task.lane.value()));
    let places: Vec<String> = places.collect();
    places.join(" ")
}

pub fn task_by_id<'a>(state: &'a BoardState, id: &str) -> Option<&'a Task> {
    let mut tasks = state.tasks.iter();
    tasks.find(|task| task.id == id)
}

fn is_in_lane(state: &BoardState, id: &str, lane: LaneId) -> bool {
    let Some(task) = task_by_id(state, id) else {
        return false;
    };
    task.lane == lane
}

/// Work stops the clock when a task leaves Running and starts it again when
/// it comes back.
fn timed_for(task: &Task, lane: LaneId, now: f64) -> Task {
    let mut next = task.clone();
    next.lane = lane;
    if lane == LaneId::Running {
        next.ended_at = None;
        return next;
    }
    let ended_at = task.ended_at.unwrap_or(now);
    next.ended_at = Some(ended_at);
    next
}

fn relocated(state: &BoardState, id: &str, change: impl FnOnce(&Task) -> Task) -> BoardState {
    let Some(task) = task_by_id(state, id) else {
        return state.clone();
    };
    let next = change(task);
    let others = state.tasks.iter().filter(|candidate| candidate.id != id);
    let mut tasks: Vec<Task> = others.cloned().collect();
    let last_move = LastMove {
        title: next.title,
        lane: next.lane,
    };
    tasks.push(next);
    BoardState {
        tasks,
        last_move: Some(last_move),
    }
}

fn submitted(state: &BoardState, id: &str, usd: f64, now: f64) -> BoardState {
    if !is_in_lane(state, id, LaneId::Running) {
        return state.clone();
    }
    relocated(state, id, |current| {
        let mut next = timed_for(current, LaneId::Review, now);
        next.cost_usd = current.cost_usd + usd;
        next
    })
}

fn spent(state: &BoardState, id: &str, usd: f64) -> BoardState {
    let mut next = state.clone();
    for task in &mut next.tasks {
        let is_working = task.id == id && task.lane == LaneId::Running;
        if is_working {
            task.cost_usd += usd;
        }
    }
    next
}

fn approved(state: &BoardState, id: &str, now: f64) -> BoardState {
    if !is_in_lane(state, id, LaneId::Review) {
        return state.clone();
    }
    relocated(state, id, |current| {
        let mut next = timed_for(current, LaneId::Done, now);
        next.was_approved = true;
        next.note = None;
        next
    })
}

fn sent_back(state: &BoardState, id: &str, note: &str, now: f64) -> BoardState {
    if !is_in_lane(state, id, LaneId::Review) {
        return state.clone();
    }
    relocated(state, id, |current| {
        let mut next = timed_for(current, LaneId::Running, now);
        next.note = Some(note.to_string());
        next
    })
}

fn moved(state: &BoardState, id: &str, to: LaneId, now: f64, is_drop: bool) -> BoardState {
    let Some(task) = task_by_id(state, id) else {
        return state.clone();
    };
    if task.lane == to {
        return state.clone();
    }
    let mut drops = task.drops;
    if is_drop {
        drops += 1;
    }
    relocated(state, id, |current| {
        let mut next = timed_for(current, to, now);
        next.was_approved = to == LaneId::Done;
        next.drops = drops;
        next
    })
}

fn apply_at(state: &BoardState, action: &BoardAction, now: f64) -> BoardState {
    match action {
        BoardAction::Submitted(id, usd) => submitted(state, id, *usd, now),
        BoardAction::Spent(id, usd) => spent(state, id, *usd),
        BoardAction::Approved(id) => approved(state, id, now),
        BoardAction::SentBack(id, note) => sent_back(state, id, note, now),
        BoardAction::Moved(id, to) => moved(state, id, *to, now, false),
        BoardAction::Dropped(id, to) => moved(state, id, *to, now, true),
    }
}

fn reducer(state: &BoardState, action: &BoardAction) -> BoardState {
    apply_at(state, action, now_ms())
}

fn has_left_review(state: &BoardState, id: &str) -> bool {
    !is_in_lane(state, id, LaneId::Review)
}

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

/// How long an agent takes to rework a task a person sent back.
pub const REWORK_MS: u64 = 4200;

pub const REWORK_USD: f64 = 0.038;

const LOOP_AFTER_MS: f64 = 3800.0;

const FIRST_SUBMIT: BoardAction = BoardAction::Submitted("returns-page", 0.026);

fn approval_step(id: &'static str, press: &'static str) -> Step {
    SessionStep::new(DECIDE_AFTER_MS, BoardAction::Approved(id))
        .by(StepBy::Person)
        .press(press)
        .answered_when(move |state: &BoardState| has_left_review(state, id))
}

fn script() -> Vec<Step> {
    vec![
        SessionStep::new(1500.0, FIRST_SUBMIT),
        approval_step("contract", "approve-contract"),
        SessionStep::new(1500.0, BoardAction::Spent("tax-rounding", 0.041)),
        SessionStep::new(1300.0, BoardAction::Submitted("couriers", 0.033)),
        approval_step("returns-page", "approve-returns-page"),
        SessionStep::new(1700.0, BoardAction::Submitted("tax-rounding", 0.052)),
        approval_step("couriers", "approve-couriers"),
    ]
}

/// Under reduced motion two tasks wait in Needs review, with their buttons
/// to read.
fn resting() -> BoardState {
    apply_at(&initial(), &FIRST_SUBMIT, loaded_at())
}

/// The board's session.
pub fn session() -> SessionConfig<BoardState, BoardAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
