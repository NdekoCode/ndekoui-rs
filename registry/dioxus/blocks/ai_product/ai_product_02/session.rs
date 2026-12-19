use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{SUGGESTIONS, SuggestionId, WAITING, WaitingId, answer_text_of, suggestion_of};

/// The answer shown under the question: a suggestion's, or the note for a
/// question the sample does not know.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnswerId {
    Suggested(SuggestionId),
    Unknown,
}

#[derive(Clone, PartialEq)]
pub struct HomeState {
    pub question: String,
    pub answer_id: Option<AnswerId>,
    /// How many of the agents have stopped to ask for the person. They
    /// arrive in the order of the list.
    pub arrived: usize,
    pub resolved: Vec<WaitingId>,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum HomeAction {
    Arrived,
    QuestionTyped(String),
    Asked,
    SuggestionPicked(SuggestionId),
    Resolved(WaitingId),
}

type Step = SessionStep<HomeState, HomeAction>;

pub fn initial() -> HomeState {
    HomeState {
        question: String::new(),
        answer_id: None,
        arrived: 0,
        resolved: Vec::new(),
        spoken: String::new(),
    }
}

/// How many agents still wait for the person.
pub fn waiting_count_of(state: &HomeState) -> usize {
    let resolved = state.resolved.len();
    state.arrived.saturating_sub(resolved)
}

fn arrived(state: &HomeState) -> HomeState {
    let Some(next) = WAITING.get(state.arrived) else {
        return state.clone();
    };
    let spoken = format!("{} needs you: {}", next.agent, next.ask);
    HomeState {
        arrived: state.arrived + 1,
        spoken,
        ..state.clone()
    }
}

fn question_typed(state: &HomeState, text: &str) -> HomeState {
    HomeState {
        question: text.to_string(),
        answer_id: None,
        ..state.clone()
    }
}

fn answer_id_of(question: &str) -> AnswerId {
    let Some(suggestion) = suggestion_of(question) else {
        return AnswerId::Unknown;
    };
    AnswerId::Suggested(suggestion.id)
}

fn asked(state: &HomeState) -> HomeState {
    let is_empty = state.question.trim().is_empty();
    if is_empty {
        return state.clone();
    }
    let answer_id = answer_id_of(&state.question);
    let spoken = answer_text_of(answer_id).to_string();
    HomeState {
        answer_id: Some(answer_id),
        spoken,
        ..state.clone()
    }
}

fn suggestion_picked(state: &HomeState, id: SuggestionId) -> HomeState {
    let found = SUGGESTIONS.iter().find(|candidate| candidate.id == id);
    let Some(suggestion) = found else {
        return state.clone();
    };
    HomeState {
        question: suggestion.question.to_string(),
        answer_id: Some(AnswerId::Suggested(id)),
        spoken: suggestion.answer.to_string(),
        ..state.clone()
    }
}

fn resolved(state: &HomeState, id: WaitingId) -> HomeState {
    let found = WAITING.iter().position(|waiting| waiting.id == id);
    let Some(index) = found else {
        return state.clone();
    };
    let has_arrived = index < state.arrived;
    let is_done = state.resolved.contains(&id);
    if !has_arrived || is_done {
        return state.clone();
    }
    let mut resolved = state.resolved.clone();
    resolved.push(id);
    let spoken = WAITING[index].done.to_string();
    HomeState {
        resolved,
        spoken,
        ..state.clone()
    }
}

pub fn reducer(state: &HomeState, action: &HomeAction) -> HomeState {
    match action {
        HomeAction::Arrived => arrived(state),
        HomeAction::QuestionTyped(text) => question_typed(state, text),
        HomeAction::Asked => asked(state),
        HomeAction::SuggestionPicked(id) => suggestion_picked(state, *id),
        HomeAction::Resolved(id) => resolved(state, *id),
    }
}

const KEY_MS: u64 = 42;

fn typing_step(index: usize, typed: String, start_after: u64) -> Step {
    let after = key_delay_of(index, start_after, KEY_MS) as f64;
    SessionStep::new(after, HomeAction::QuestionTyped(typed)).by(StepBy::Demo)
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let numbered = prefixes.into_iter().enumerate();
    numbered
        .map(|(index, typed)| typing_step(index, typed, start_after))
        .collect()
}

fn arrival_after_of(index: usize) -> f64 {
    if index == 0 {
        return 900.0;
    }
    750.0
}

/// The agents arrive on their own, so they keep arriving after a person
/// takes over.
fn arrivals() -> Vec<Step> {
    let indexes = 0..WAITING.len();
    indexes
        .map(|index| SessionStep::new(arrival_after_of(index), HomeAction::Arrived))
        .collect()
}

pub fn script() -> Vec<Step> {
    let question = SUGGESTIONS[0].question;
    let asks = SessionStep::new(450.0, HomeAction::Asked)
        .by(StepBy::Demo)
        .press("ask");
    let writer = WaitingId::Writer;
    let approves = SessionStep::new(2800.0, HomeAction::Resolved(writer))
        .by(StepBy::Demo)
        .press(writer.press());
    [
        arrivals(),
        typing_steps(question, 1500),
        vec![asks, approves],
    ]
    .concat()
}

pub fn resting() -> HomeState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    HomeState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 4200.0;
