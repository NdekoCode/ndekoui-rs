use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{PAGES, SitePage};
use super::matching::suggestions_of;

#[derive(Clone, PartialEq)]
pub struct SearchState {
    pub query: String,
    pub is_open: bool,
    /// The suggestion Enter opens. Nothing is highlighted before the arrows are used.
    pub active_index: i32,
}

#[derive(Clone, PartialEq)]
pub enum SearchAction {
    Typed { value: String },
    Focused,
    Moved { by: i32 },
    Escaped,
    Closed,
}

type Step = SessionStep<SearchState, SearchAction>;

const SUGGESTION_LIMIT: usize = 5;

const NOTHING_HIGHLIGHTED: i32 = -1;

pub fn initial() -> SearchState {
    SearchState {
        query: String::new(),
        is_open: false,
        active_index: NOTHING_HIGHLIGHTED,
    }
}

pub fn suggestions_in(state: &SearchState) -> Vec<&'static SitePage> {
    suggestions_of(PAGES, &state.query, SUGGESTION_LIMIT)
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

fn moved(state: &SearchState, by: i32) -> SearchState {
    let found = suggestions_in(state);
    let count = i32::try_from(found.len()).unwrap_or_default();
    if count == 0 {
        return state.clone();
    }
    if !state.is_open {
        let first_index = next_index_of(NOTHING_HIGHLIGHTED, by, count);
        return SearchState {
            is_open: true,
            active_index: first_index,
            ..state.clone()
        };
    }
    let active_index = next_index_of(state.active_index, by, count);
    SearchState {
        active_index,
        ..state.clone()
    }
}

/// Escape closes the list first, and clears the field when the list is already closed.
fn escaped(state: &SearchState) -> SearchState {
    if state.is_open {
        return SearchState {
            is_open: false,
            active_index: NOTHING_HIGHLIGHTED,
            ..state.clone()
        };
    }
    initial()
}

pub fn reducer(state: &SearchState, action: &SearchAction) -> SearchState {
    match action {
        SearchAction::Typed { value } => SearchState {
            query: value.clone(),
            is_open: true,
            active_index: NOTHING_HIGHLIGHTED,
        },
        SearchAction::Focused => SearchState {
            is_open: true,
            ..state.clone()
        },
        SearchAction::Moved { by } => moved(state, *by),
        SearchAction::Escaped => escaped(state),
        SearchAction::Closed => SearchState {
            is_open: false,
            active_index: NOTHING_HIGHLIGHTED,
            ..state.clone()
        },
    }
}

const QUERY: &str = "winter dolomites";

const KEY_MS: u64 = 70;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, SearchAction::Typed { value }).by(StepBy::Demo)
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
    SessionStep::new(after, SearchAction::Moved { by })
        .by(StepBy::Demo)
        .press(press)
}

/// A person types the words of the link they followed, walks the suggestions with the arrows and
/// leaves with Escape twice: the round ends on the empty field it started from.
pub fn script() -> Vec<Step> {
    [
        typing(QUERY, 1400),
        vec![
            arrow(1200.0, 1),
            arrow(700.0, 1),
            arrow(700.0, -1),
            SessionStep::new(1900.0, SearchAction::Escaped)
                .by(StepBy::Demo)
                .press("key-escape"),
            SessionStep::new(800.0, SearchAction::Escaped).by(StepBy::Demo),
        ],
    ]
    .concat()
}

/// Under reduced motion the words are in the field and the best page is highlighted.
pub fn resting() -> SearchState {
    SearchState {
        query: QUERY.to_string(),
        is_open: true,
        active_index: 0,
    }
}

pub const LOOP_AFTER_MS: f64 = 2600.0;
