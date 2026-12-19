use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{AGENT_MOVES, PAY_MOVE, PageId, PointerTarget};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    Agent,
    Person,
}

/// What the browser showed after one move, the agent's or the person's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub id: usize,
    pub actor: Actor,
    pub text: &'static str,
    pub page: PageId,
    pub pointer: Option<PointerTarget>,
    /// 1 or 2 years.
    pub period: u8,
    pub has_addon: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ApprovalStatus {
    NotAsked,
    Pending,
    Approved,
    Denied,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Running,
    Done,
    Stopped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, PartialEq)]
pub struct ComputerState {
    pub status: SessionStatus,
    pub frames: Vec<Frame>,
    pub moves_done: usize,
    pub control: Actor,
    pub is_paused: bool,
    pub approval: ApprovalStatus,
    /// The frame being looked at, or None to follow the live one.
    pub viewed: Option<usize>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

#[derive(Clone, Copy)]
pub enum ComputerAction {
    Started,
    Moved,
    Paused,
    TookOver,
    HandedBack,
    Addon,
    Period(u8),
    Decided(Decision),
    Stopped,
    Viewed(Option<usize>),
}

type Step = SessionStep<ComputerState, ComputerAction>;

const BLANK: Frame = Frame {
    id: 0,
    actor: Actor::Agent,
    text: "Started a browser",
    page: PageId::Blank,
    pointer: None,
    period: 1,
    has_addon: true,
};

pub fn initial() -> ComputerState {
    ComputerState {
        status: SessionStatus::Running,
        frames: vec![BLANK],
        moves_done: 0,
        control: Actor::Agent,
        is_paused: false,
        approval: ApprovalStatus::NotAsked,
        viewed: None,
        started_at: None,
        ended_at: None,
    }
}

pub fn live_frame_of(state: &ComputerState) -> Frame {
    let last = state.frames.last();
    let Some(last) = last else {
        return BLANK;
    };
    *last
}

pub fn shown_frame_of(state: &ComputerState) -> Frame {
    let Some(index) = state.viewed else {
        return live_frame_of(state);
    };
    let viewed = state.frames.get(index);
    let Some(viewed) = viewed else {
        return live_frame_of(state);
    };
    *viewed
}

pub fn is_agent_held(state: &ComputerState) -> bool {
    let is_over = state.status != SessionStatus::Running;
    let has_person = state.control == Actor::Person;
    let is_waiting = state.is_paused || has_person;
    is_over || is_waiting
}

/// The state with `frame` added after the others.
fn with_frame(state: &ComputerState, frame: Frame) -> ComputerState {
    let mut frames = state.frames.clone();
    let id = frames.len();
    frames.push(Frame { id, ..frame });
    ComputerState {
        frames,
        ..state.clone()
    }
}

fn moved(state: &ComputerState, now: f64) -> ComputerState {
    let next_move = AGENT_MOVES.get(state.moves_done);
    let Some(next_move) = next_move else {
        return state.clone();
    };
    let is_waiting_for_yes = state.approval == ApprovalStatus::Pending;
    let cannot_move = is_waiting_for_yes || is_agent_held(state);
    if cannot_move {
        return state.clone();
    }
    let live = live_frame_of(state);
    let frame = Frame {
        actor: Actor::Agent,
        text: next_move.text,
        page: next_move.page,
        pointer: next_move.pointer,
        ..live
    };
    let next = with_frame(state, frame);
    let moves_done = state.moves_done + 1;
    let is_pay_move = state.moves_done == PAY_MOVE;
    if is_pay_move {
        return ComputerState {
            moves_done,
            approval: ApprovalStatus::Pending,
            ..next
        };
    }
    let is_last = moves_done == AGENT_MOVES.len();
    if is_last {
        return ComputerState {
            moves_done,
            status: SessionStatus::Done,
            ended_at: Some(now),
            ..next
        };
    }
    ComputerState { moves_done, ..next }
}

/// A change the person makes in the form, while they have the controls.
fn person_changed(state: &ComputerState, frame: Frame) -> ComputerState {
    let live = live_frame_of(state);
    let is_on_form = live.page == PageId::Renew;
    let is_running = state.status == SessionStatus::Running;
    let can_act = state.control == Actor::Person && is_running;
    let can_change = is_on_form && can_act;
    if !can_change {
        return state.clone();
    }
    with_frame(state, frame)
}

fn addon_text_of(has_addon: bool) -> &'static str {
    if has_addon {
        return "You added privacy protection";
    }
    "You removed privacy protection"
}

fn period_text_of(period: u8) -> &'static str {
    if period == 1 {
        return "You chose 1 year";
    }
    "You chose 2 years"
}

fn addon_toggled(state: &ComputerState) -> ComputerState {
    let live = live_frame_of(state);
    let has_addon = !live.has_addon;
    let frame = Frame {
        actor: Actor::Person,
        text: addon_text_of(has_addon),
        pointer: None,
        has_addon,
        ..live
    };
    person_changed(state, frame)
}

fn period_chosen(state: &ComputerState, period: u8) -> ComputerState {
    let live = live_frame_of(state);
    let frame = Frame {
        actor: Actor::Person,
        text: period_text_of(period),
        pointer: None,
        period,
        ..live
    };
    person_changed(state, frame)
}

fn decided(state: &ComputerState, decision: Decision, now: f64) -> ComputerState {
    if state.approval != ApprovalStatus::Pending {
        return state.clone();
    }
    if decision == Decision::Approved {
        return ComputerState {
            approval: ApprovalStatus::Approved,
            ..state.clone()
        };
    }
    let live = live_frame_of(state);
    let frame = Frame {
        actor: Actor::Person,
        text: "You denied the payment. Nothing was charged",
        pointer: None,
        ..live
    };
    let denied = with_frame(state, frame);
    ComputerState {
        approval: ApprovalStatus::Denied,
        status: SessionStatus::Stopped,
        ended_at: Some(now),
        ..denied
    }
}

fn stopped(state: &ComputerState, now: f64) -> ComputerState {
    if state.status != SessionStatus::Running {
        return state.clone();
    }
    let live = live_frame_of(state);
    let frame = Frame {
        actor: Actor::Person,
        text: "You stopped the session",
        pointer: None,
        ..live
    };
    let next = with_frame(state, frame);
    ComputerState {
        status: SessionStatus::Stopped,
        approval: ApprovalStatus::NotAsked,
        ended_at: Some(now),
        ..next
    }
}

fn viewed(state: &ComputerState, index: Option<usize>) -> ComputerState {
    let last = state.frames.len().saturating_sub(1);
    let Some(index) = index else {
        return ComputerState {
            viewed: None,
            ..state.clone()
        };
    };
    if index >= last {
        return ComputerState {
            viewed: None,
            ..state.clone()
        };
    }
    ComputerState {
        viewed: Some(index),
        ..state.clone()
    }
}

fn apply_at(state: &ComputerState, action: &ComputerAction, now: f64) -> ComputerState {
    match action {
        ComputerAction::Started => ComputerState {
            started_at: Some(now),
            ..state.clone()
        },
        ComputerAction::Moved => moved(state, now),
        ComputerAction::Paused => ComputerState {
            is_paused: !state.is_paused,
            ..state.clone()
        },
        ComputerAction::TookOver => ComputerState {
            control: Actor::Person,
            viewed: None,
            ..state.clone()
        },
        ComputerAction::HandedBack => ComputerState {
            control: Actor::Agent,
            ..state.clone()
        },
        ComputerAction::Addon => addon_toggled(state),
        ComputerAction::Period(period) => period_chosen(state, *period),
        ComputerAction::Decided(decision) => decided(state, *decision, now),
        ComputerAction::Stopped => stopped(state, now),
        ComputerAction::Viewed(index) => viewed(state, *index),
    }
}

pub fn reducer(state: &ComputerState, action: &ComputerAction) -> ComputerState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_decided(state: &ComputerState) -> bool {
    state.approval != ApprovalStatus::Pending
}

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

fn demo_step(after: f64, action: ComputerAction, press: &'static str) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(press)
}

pub fn script() -> Vec<Step> {
    vec![
        SessionStep::new(500.0, ComputerAction::Started),
        SessionStep::new(700.0, ComputerAction::Moved),
        SessionStep::new(1600.0, ComputerAction::Moved),
        SessionStep::new(1600.0, ComputerAction::Moved),
        demo_step(1700.0, ComputerAction::TookOver, "takeover"),
        demo_step(1500.0, ComputerAction::Addon, "addon"),
        demo_step(1700.0, ComputerAction::HandedBack, "takeover"),
        SessionStep::new(1300.0, ComputerAction::Moved),
        SessionStep::new(DECIDE_AFTER_MS, ComputerAction::Decided(Decision::Approved))
            .by(StepBy::Person)
            .press("allow")
            .answered_when(has_decided),
        SessionStep::new(1300.0, ComputerAction::Moved),
    ]
}

/// The clock the resting state is played on.
const RESTING_START_MS: f64 = 1000.0;

pub fn resting() -> ComputerState {
    let mut state = initial();
    let mut now = RESTING_START_MS;
    for step in script() {
        now += step.after;
        state = apply_at(&state, &step.action, now);
    }
    state
}

pub const LOOP_AFTER_MS: f64 = 3800.0;
