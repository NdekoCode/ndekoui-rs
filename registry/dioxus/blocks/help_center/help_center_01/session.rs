use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::Article;
use super::matching::matches_of;

#[derive(Clone, PartialEq)]
pub struct HelpState {
    pub query: String,
    pub is_open: bool,
    /// The suggestion Enter opens. Nothing is highlighted before the arrows are used.
    pub active_index: i32,
}

#[derive(Clone, PartialEq)]
pub enum HelpAction {
    Typed { value: String },
    Focused,
    Moved { by: i32 },
    Escaped,
    Closed,
}

type Step = SessionStep<HelpState, HelpAction>;

const SUGGESTION_LIMIT: usize = 5;

const NOTHING_HIGHLIGHTED: i32 = -1;

pub fn initial() -> HelpState {
    HelpState {
        query: String::new(),
        is_open: false,
        active_index: NOTHING_HIGHLIGHTED,
    }
}

pub fn suggestions_in(state: &HelpState) -> Vec<&'static Article> {
    let matches = matches_of(&state.query);
    let suggested = matches.into_iter().take(SUGGESTION_LIMIT);
    suggested.collect()
}

/// The first arrow lands on the first or the last row, then the highlight wraps around the list.
fn next_index_of(current: i32, by: i32, count: i32) -> i32 {
    if current == NOTHING_HIGHLIGHTED {
        if by == 1 {
            return 0;
        }
        return count - 1;
    }
    let moved = current + by + count;
    moved % count
}

fn moved(state: &HelpState, by: i32) -> HelpState {
    let found = suggestions_in(state);
    let count = i32::try_from(found.len()).unwrap_or_default();
    if count == 0 {
        return state.clone();
    }
    if !state.is_open {
        let first_index = next_index_of(NOTHING_HIGHLIGHTED, by, count);
        return HelpState {
            is_open: true,
            active_index: first_index,
            ..state.clone()
        };
    }
    let active_index = next_index_of(state.active_index, by, count);
    HelpState {
        active_index,
        ..state.clone()
    }
}

/// Escape closes the suggestions first, and clears the field when they are already closed.
fn escaped(state: &HelpState) -> HelpState {
    if state.is_open {
        return HelpState {
            is_open: false,
            active_index: NOTHING_HIGHLIGHTED,
            ..state.clone()
        };
    }
    initial()
}

pub fn reducer(state: &HelpState, action: &HelpAction) -> HelpState {
    match action {
        HelpAction::Typed { value } => HelpState {
            query: value.clone(),
            is_open: true,
            active_index: NOTHING_HIGHLIGHTED,
        },
        HelpAction::Focused => HelpState {
            is_open: true,
            ..state.clone()
        },
        HelpAction::Moved { by } => moved(state, *by),
        HelpAction::Escaped => escaped(state),
        HelpAction::Closed => HelpState {
            is_open: false,
            active_index: NOTHING_HIGHLIGHTED,
            ..state.clone()
        },
    }
}

const QUERY: &str = "payslip";

const KEY_MS: u64 = 110;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, HelpAction::Typed { value }).by(StepBy::Demo)
        })
        .collect()
}

fn press_of(by: i32) -> &'static str {
    if by == -1 {
        return "key-up";
    }
    "key-down"
}

fn arrow(after: f64, by: i32) -> Step {
    let press = press_of(by);
    SessionStep::new(after, HelpAction::Moved { by })
        .by(StepBy::Demo)
        .press(press)
}

/// Someone types a word slowly enough for the counts below to follow each letter, walks the
/// suggestions, and leaves with Escape twice: the round ends on the empty field it started from.
pub fn script() -> Vec<Step> {
    [
        typing(QUERY, 1500),
        vec![
            arrow(1400.0, 1),
            arrow(700.0, 1),
            SessionStep::new(2000.0, HelpAction::Escaped)
                .by(StepBy::Demo)
                .press("key-escape"),
            SessionStep::new(900.0, HelpAction::Escaped).by(StepBy::Demo),
        ],
    ]
    .concat()
}

/// Under reduced motion the word is typed, the counts show the matches and the best one is
/// highlighted.
pub fn resting() -> HelpState {
    HelpState {
        query: QUERY.to_string(),
        is_open: true,
        active_index: 0,
    }
}

pub const LOOP_AFTER_MS: f64 = 2600.0;
