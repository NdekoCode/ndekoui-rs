use std::collections::BTreeMap;

use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::run_session::resting_of;
use crate::components::ui::morph_button::MorphState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallStatus {
    Ringing,
    Live,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoneBy {
    Assistant,
    Person,
}

/// Who ticked each finished to-do, by to-do id.
pub type DoneByMap = BTreeMap<&'static str, DoneBy>;

#[derive(Clone, Debug, PartialEq)]
pub struct VoiceState {
    pub status: CallStatus,
    pub is_muted: bool,
    pub lines_shown: usize,
    pub notes_shown: usize,
    pub todos_shown: usize,
    pub done_by: DoneByMap,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
    /// Whether the summary is unshared, being shared or shared.
    pub share: MorphState,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VoiceAction {
    Started,
    Line,
    Note,
    Todo,
    Did(&'static str),
    Toggled(&'static str),
    Muted,
    Ended,
    Sharing,
    Shared,
    Batch(Vec<VoiceAction>),
}

type Step = SessionStep<VoiceState, VoiceAction>;

pub const SHARE_MS: u32 = 900;

const LOOP_AFTER_MS: f64 = 4200.0;

fn initial() -> VoiceState {
    VoiceState {
        status: CallStatus::Ringing,
        is_muted: false,
        lines_shown: 0,
        notes_shown: 0,
        todos_shown: 0,
        done_by: DoneByMap::new(),
        started_at: None,
        ended_at: None,
        share: MorphState::Idle,
    }
}

fn toggled(state: &VoiceState, id: &'static str) -> VoiceState {
    let mut done_by = state.done_by.clone();
    let was_done = done_by.remove(id).is_some();
    if !was_done {
        done_by.insert(id, DoneBy::Person);
    }
    VoiceState {
        done_by,
        ..state.clone()
    }
}

fn did(state: &VoiceState, id: &'static str) -> VoiceState {
    let mut done_by = state.done_by.clone();
    done_by.insert(id, DoneBy::Assistant);
    VoiceState {
        done_by,
        ..state.clone()
    }
}

fn ended(state: &VoiceState, now: f64) -> VoiceState {
    if state.status != CallStatus::Live {
        return state.clone();
    }
    VoiceState {
        status: CallStatus::Ended,
        ended_at: Some(now),
        ..state.clone()
    }
}

fn shared(state: &VoiceState) -> VoiceState {
    if state.share != MorphState::Busy {
        return state.clone();
    }
    VoiceState {
        share: MorphState::Done,
        ..state.clone()
    }
}

/// Once the call has ended nothing more is said or written.
fn while_live(state: &VoiceState, next: VoiceState) -> VoiceState {
    if state.status == CallStatus::Live {
        return next;
    }
    state.clone()
}

fn batched(state: &VoiceState, actions: &[VoiceAction], now: f64) -> VoiceState {
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn apply_at(state: &VoiceState, action: &VoiceAction, now: f64) -> VoiceState {
    match action {
        VoiceAction::Started => VoiceState {
            status: CallStatus::Live,
            started_at: Some(now),
            ..state.clone()
        },
        VoiceAction::Line => {
            let next = VoiceState {
                lines_shown: state.lines_shown + 1,
                ..state.clone()
            };
            while_live(state, next)
        }
        VoiceAction::Note => {
            let next = VoiceState {
                notes_shown: state.notes_shown + 1,
                ..state.clone()
            };
            while_live(state, next)
        }
        VoiceAction::Todo => {
            let next = VoiceState {
                todos_shown: state.todos_shown + 1,
                ..state.clone()
            };
            while_live(state, next)
        }
        VoiceAction::Did(id) => while_live(state, did(state, id)),
        VoiceAction::Toggled(id) => toggled(state, id),
        VoiceAction::Muted => VoiceState {
            is_muted: !state.is_muted,
            ..state.clone()
        },
        VoiceAction::Ended => ended(state, now),
        VoiceAction::Sharing => VoiceState {
            share: MorphState::Busy,
            ..state.clone()
        },
        VoiceAction::Shared => shared(state),
        VoiceAction::Batch(actions) => batched(state, actions, now),
    }
}

fn reducer(state: &VoiceState, action: &VoiceAction) -> VoiceState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn frame(after: f64, actions: Vec<VoiceAction>) -> Step {
    SessionStep::new(after, VoiceAction::Batch(actions))
}

/// The call rings, then the person and the assistant talk while notes and
/// to-dos are written, and the demonstration ends the call.
fn script() -> Vec<Step> {
    let end = SessionStep::new(2600.0, VoiceAction::Ended)
        .by(StepBy::Demo)
        .press("end");
    vec![
        frame(700.0, vec![VoiceAction::Started]),
        frame(900.0, vec![VoiceAction::Line]),
        frame(1900.0, vec![VoiceAction::Note]),
        frame(900.0, vec![VoiceAction::Line]),
        frame(2000.0, vec![VoiceAction::Line]),
        frame(1500.0, vec![VoiceAction::Todo]),
        frame(800.0, vec![VoiceAction::Todo]),
        frame(
            1100.0,
            vec![VoiceAction::Line, VoiceAction::Did("t2"), VoiceAction::Note],
        ),
        frame(2400.0, vec![VoiceAction::Line]),
        frame(1300.0, vec![VoiceAction::Todo]),
        frame(900.0, vec![VoiceAction::Note, VoiceAction::Todo]),
        frame(1000.0, vec![VoiceAction::Line, VoiceAction::Did("t3")]),
        end,
    ]
}

/// The call's session. Under reduced motion it rests on the summary of the
/// ended call.
pub fn session() -> SessionConfig<VoiceState, VoiceAction> {
    let script = script();
    let resting = resting_of(initial(), &script, apply_at);
    SessionConfig::new(reducer, initial(), resting, script, LOOP_AFTER_MS)
}
