use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

#[derive(Clone, Copy, PartialEq)]
pub enum Answer {
    Yes,
    No,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FeedbackStatus {
    Asking,
    Explaining,
    Thanked,
}

#[derive(Clone, PartialEq)]
pub struct FeedbackState {
    pub status: FeedbackStatus,
    pub reason: String,
    /// True once a reason went out with the answer.
    pub has_note: bool,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum FeedbackAction {
    Answered { answer: Answer },
    Typed { value: String },
    Sent,
    Skipped,
    Changed,
}

type Step = SessionStep<FeedbackState, FeedbackAction>;

const THANKS_SPOKEN: &str = "Thanks for letting us know";

pub fn initial() -> FeedbackState {
    FeedbackState {
        status: FeedbackStatus::Asking,
        reason: String::new(),
        has_note: false,
        spoken: String::new(),
    }
}

fn answered(state: &FeedbackState, answer: Answer) -> FeedbackState {
    if state.status == FeedbackStatus::Thanked {
        return state.clone();
    }
    if answer == Answer::Yes {
        return FeedbackState {
            status: FeedbackStatus::Thanked,
            has_note: false,
            spoken: THANKS_SPOKEN.to_string(),
            ..state.clone()
        };
    }
    FeedbackState {
        status: FeedbackStatus::Explaining,
        spoken: String::new(),
        ..state.clone()
    }
}

fn sent(state: &FeedbackState) -> FeedbackState {
    if state.status != FeedbackStatus::Explaining {
        return state.clone();
    }
    let reason = state.reason.trim();
    let has_note = !reason.is_empty();
    if !has_note {
        return state.clone();
    }
    FeedbackState {
        status: FeedbackStatus::Thanked,
        has_note,
        spoken: "Thanks, your note was sent to the team that writes these articles".to_string(),
        ..state.clone()
    }
}

fn skipped(state: &FeedbackState) -> FeedbackState {
    if state.status != FeedbackStatus::Explaining {
        return state.clone();
    }
    FeedbackState {
        status: FeedbackStatus::Thanked,
        reason: String::new(),
        has_note: false,
        spoken: THANKS_SPOKEN.to_string(),
    }
}

fn changed() -> FeedbackState {
    FeedbackState {
        spoken: "Was this article helpful?".to_string(),
        ..initial()
    }
}

pub fn reducer(state: &FeedbackState, action: &FeedbackAction) -> FeedbackState {
    match action {
        FeedbackAction::Answered { answer } => answered(state, *answer),
        FeedbackAction::Typed { value } => FeedbackState {
            reason: value.clone(),
            ..state.clone()
        },
        FeedbackAction::Sent => sent(state),
        FeedbackAction::Skipped => skipped(state),
        FeedbackAction::Changed => changed(),
    }
}

const REASON: &str = "The steps for someone who already left are missing";

const KEY_MS: u64 = 40;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, FeedbackAction::Typed { value }).by(StepBy::Demo)
        })
        .collect()
}

/// A reader answers No, says what was missing and sends it; the question turns into a thank-you.
pub fn script() -> Vec<Step> {
    let answer_no = FeedbackAction::Answered { answer: Answer::No };
    [
        vec![
            SessionStep::new(1800.0, answer_no)
                .by(StepBy::Demo)
                .press("answer-no"),
        ],
        typing(REASON, 1100),
        vec![
            SessionStep::new(700.0, FeedbackAction::Sent)
                .by(StepBy::Demo)
                .press("send"),
        ],
    ]
    .concat()
}

/// Under reduced motion the reader has said what was missing and the thank-you stands in place.
pub fn resting() -> FeedbackState {
    FeedbackState {
        status: FeedbackStatus::Thanked,
        reason: REASON.to_string(),
        has_note: true,
        spoken: String::new(),
    }
}

pub const LOOP_AFTER_MS: f64 = 3400.0;
