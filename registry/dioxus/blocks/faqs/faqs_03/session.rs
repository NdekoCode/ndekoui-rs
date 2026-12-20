use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::ALL_TOPICS;

#[derive(Clone, PartialEq)]
pub struct FaqState {
    pub query: String,
    /// `all`, or the topic the list is narrowed to.
    pub topic: &'static str,
    pub open_ids: Vec<String>,
    pub copied_id: Option<&'static str>,
    pub linked_id: Option<&'static str>,
}

#[derive(Clone, PartialEq)]
pub enum FaqAction {
    Typed { value: String },
    TopicPicked { topic: &'static str },
    Opened { ids: Vec<String> },
    Cleared,
    Copied { id: &'static str },
    CopyCleared,
    Linked { id: &'static str },
}

type Step = SessionStep<FaqState, FaqAction>;

pub fn initial() -> FaqState {
    FaqState {
        query: String::new(),
        topic: ALL_TOPICS,
        open_ids: Vec::new(),
        copied_id: None,
        linked_id: None,
    }
}

/// Whether the demonstration presses the control that `prefix` and `id` name, such as
/// `copy-split`.
pub fn is_pressed_on(pressed: Option<&str>, prefix: &str, id: &str) -> bool {
    let pressed_id = pressed.and_then(|control| control.strip_prefix(prefix));
    pressed_id == Some(id)
}

/// The address names one question: the list shows every question with that one open.
fn linked(state: &FaqState, id: &'static str) -> FaqState {
    FaqState {
        query: String::new(),
        topic: ALL_TOPICS,
        open_ids: vec![id.to_string()],
        linked_id: Some(id),
        ..state.clone()
    }
}

pub fn reducer(state: &FaqState, action: &FaqAction) -> FaqState {
    match action {
        FaqAction::Typed { value } => FaqState {
            query: value.clone(),
            ..state.clone()
        },
        FaqAction::TopicPicked { topic } => FaqState {
            topic,
            ..state.clone()
        },
        FaqAction::Opened { ids } => FaqState {
            open_ids: ids.clone(),
            ..state.clone()
        },
        FaqAction::Cleared => FaqState {
            query: String::new(),
            ..state.clone()
        },
        FaqAction::Copied { id } => FaqState {
            copied_id: Some(*id),
            ..state.clone()
        },
        FaqAction::CopyCleared => FaqState {
            copied_id: None,
            ..state.clone()
        },
        FaqAction::Linked { id } => linked(state, id),
    }
}

pub const COPIED_MS: u64 = 1600;

const KEY_MS: u64 = 260;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, FaqAction::Typed { value }).by(StepBy::Demo)
        })
        .collect()
}

fn demo(after: f64, control: &'static str, action: FaqAction) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(control)
}

/// Someone types "cafe" and finds the question with its accent, opens it and copies its link,
/// clears the search and filters by topic, then types a word nothing matches and meets the person
/// to ask.
pub fn script() -> Vec<Step> {
    let opened = FaqAction::Opened {
        ids: vec!["split".to_string()],
    };
    let payments = FaqAction::TopicPicked { topic: "payments" };
    let every_topic = FaqAction::TopicPicked { topic: ALL_TOPICS };
    [
        typing("cafe", 1000),
        vec![
            demo(1500.0, "trigger-split", opened),
            demo(1700.0, "copy-split", FaqAction::Copied { id: "split" }),
            demo(2400.0, "clear", FaqAction::Cleared),
            demo(1500.0, "topic-payments", payments),
            demo(1800.0, "topic-all", every_topic),
        ],
        typing("zzq", 1400),
        vec![demo(2600.0, "clear-search", FaqAction::Cleared)],
    ]
    .concat()
}

/// Under reduced motion the word is typed, the question with its accent is marked and open.
pub fn resting() -> FaqState {
    FaqState {
        query: "cafe".to_string(),
        open_ids: vec!["split".to_string()],
        ..initial()
    }
}

pub const LOOP_AFTER_MS: f64 = 2600.0;
