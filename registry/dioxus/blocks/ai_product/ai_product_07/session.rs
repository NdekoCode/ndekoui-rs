use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{DEMO_KEYWORD, DEMO_PICK, DirectionId, RESULT_COUNT, direction_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Picking,
    Brief,
    Generating,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DirectionState {
    pub phase: Phase,
    pub picked_id: Option<DirectionId>,
    pub keywords: Vec<String>,
    pub progress: u32,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DirectionAction {
    Picked(DirectionId),
    KeywordEdited { index: usize, text: String },
    GenerateStarted,
    Progressed,
    StartedOver,
}

type Step = SessionStep<DirectionState, DirectionAction>;

pub fn initial() -> DirectionState {
    DirectionState {
        phase: Phase::Picking,
        picked_id: None,
        keywords: Vec::new(),
        progress: 0,
        spoken: String::new(),
    }
}

const PROGRESS_STEP: u32 = 15;

const FULL: u32 = 100;

fn picked(state: &DirectionState, id: DirectionId) -> DirectionState {
    if state.phase == Phase::Generating {
        return state.clone();
    }
    let direction = direction_of(id);
    let keywords = direction.keywords.map(String::from);
    let spoken = format!("{} picked. Its brief is ready to edit", direction.name);
    DirectionState {
        phase: Phase::Brief,
        picked_id: Some(id),
        keywords: keywords.to_vec(),
        progress: 0,
        spoken,
    }
}

fn keyword_edited(state: &DirectionState, index: usize, text: &str) -> DirectionState {
    let has_brief = state.picked_id.is_some();
    if !has_brief {
        return state.clone();
    }
    let mut keywords = state.keywords.clone();
    if let Some(keyword) = keywords.get_mut(index) {
        *keyword = text.to_string();
    }
    DirectionState {
        keywords,
        ..state.clone()
    }
}

fn can_generate(phase: Phase) -> bool {
    let is_brief = phase == Phase::Brief;
    let is_done = phase == Phase::Done;
    is_brief || is_done
}

fn generate_started(state: &DirectionState) -> DirectionState {
    if !can_generate(state.phase) {
        return state.clone();
    }
    DirectionState {
        phase: Phase::Generating,
        progress: 0,
        spoken: String::from("Generating options"),
        ..state.clone()
    }
}

fn progressed(state: &DirectionState) -> DirectionState {
    if state.phase != Phase::Generating {
        return state.clone();
    }
    let advanced = state.progress + PROGRESS_STEP;
    let next = advanced.min(FULL);
    if next < FULL {
        return DirectionState {
            progress: next,
            ..state.clone()
        };
    }
    DirectionState {
        phase: Phase::Done,
        progress: FULL,
        spoken: format!("{RESULT_COUNT} options generated"),
        ..state.clone()
    }
}

pub fn reducer(state: &DirectionState, action: &DirectionAction) -> DirectionState {
    match action {
        DirectionAction::Picked(id) => picked(state, *id),
        DirectionAction::KeywordEdited { index, text } => keyword_edited(state, *index, text),
        DirectionAction::GenerateStarted => generate_started(state),
        DirectionAction::Progressed => progressed(state),
        DirectionAction::StartedOver => initial(),
    }
}

fn has_picked(state: &DirectionState) -> bool {
    state.picked_id.is_some()
}

fn has_generated(state: &DirectionState) -> bool {
    let is_generating = state.phase == Phase::Generating;
    let is_done = state.phase == Phase::Done;
    is_generating || is_done
}

const KEY_MS: u64 = 85;

fn edit_step(index: usize, typed: String, start_after: u64) -> Step {
    let after = key_delay_of(index, start_after, KEY_MS) as f64;
    let action = DirectionAction::KeywordEdited {
        index: DEMO_KEYWORD.index,
        text: typed,
    };
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// The demonstration clears the keyword, then types the new one.
fn edit_steps(text: &str, start_after: u64) -> Vec<Step> {
    let mut prefixes = vec![String::new()];
    prefixes.extend(prefixes_of(text));
    let numbered = prefixes.into_iter().enumerate();
    numbered
        .map(|(index, typed)| edit_step(index, typed, start_after))
        .collect()
}

/// The steps a generation takes to reach 100.
const PROGRESS_STEPS: u32 = FULL.div_ceil(PROGRESS_STEP);

/// The generation is the agent's work: it goes on once a person has taken
/// over.
fn generation() -> Vec<Step> {
    let steps = 0..PROGRESS_STEPS;
    steps
        .map(|_| SessionStep::new(430.0, DirectionAction::Progressed))
        .collect()
}

pub fn script() -> Vec<Step> {
    let pick = SessionStep::new(1700.0, DirectionAction::Picked(DEMO_PICK))
        .by(StepBy::Person)
        .press(DEMO_PICK.press())
        .answered_when(has_picked);
    let generate = SessionStep::new(1300.0, DirectionAction::GenerateStarted)
        .by(StepBy::Person)
        .press("generate")
        .answered_when(has_generated);
    let edits = edit_steps(DEMO_KEYWORD.text, 1900);
    [vec![pick], edits, vec![generate], generation()].concat()
}

pub fn resting() -> DirectionState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    DirectionState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 5200.0;
