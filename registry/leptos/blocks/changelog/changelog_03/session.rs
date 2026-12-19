use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{NOTES, READ_AT_START};

#[derive(Clone, PartialEq)]
pub struct NewsState {
    pub is_open: bool,
    pub read_ids: Vec<&'static str>,
}

#[derive(Clone, PartialEq)]
pub enum NewsAction {
    Opened,
    Closed,
    Read { id: &'static str },
    AllRead,
}

type Step = SessionStep<NewsState, NewsAction>;

pub fn initial() -> NewsState {
    NewsState {
        is_open: false,
        read_ids: READ_AT_START.to_vec(),
    }
}

pub fn unread_count_of(read_ids: &[&'static str]) -> usize {
    let unread = NOTES.iter().filter(|note| !read_ids.contains(&note.id));
    unread.count()
}

fn read(state: &NewsState, id: &'static str) -> NewsState {
    if state.read_ids.contains(&id) {
        return state.clone();
    }
    let mut read_ids = state.read_ids.clone();
    read_ids.push(id);
    NewsState {
        read_ids,
        ..state.clone()
    }
}

fn all_read_ids() -> Vec<&'static str> {
    let ids = NOTES.iter().map(|note| note.id);
    ids.collect()
}

pub fn reducer(state: &NewsState, action: &NewsAction) -> NewsState {
    match action {
        NewsAction::Opened => NewsState {
            is_open: true,
            ..state.clone()
        },
        NewsAction::Closed => NewsState {
            is_open: false,
            ..state.clone()
        },
        NewsAction::Read { id } => read(state, id),
        NewsAction::AllRead => NewsState {
            read_ids: all_read_ids(),
            ..state.clone()
        },
    }
}

/// Someone opens the list, reads two notes so the count rolls down, marks the rest as read and
/// closes it: a round ends with nothing left to read, and starts again with three unread.
pub fn script() -> Vec<Step> {
    vec![
        SessionStep::new(2000.0, NewsAction::Opened)
            .by(StepBy::Demo)
            .press("trigger"),
        SessionStep::new(2200.0, NewsAction::Read { id: "quiet-hours" })
            .by(StepBy::Demo)
            .press("note-quiet-hours"),
        SessionStep::new(1500.0, NewsAction::Read { id: "zone-strip" })
            .by(StepBy::Demo)
            .press("note-zone-strip"),
        SessionStep::new(1800.0, NewsAction::AllRead)
            .by(StepBy::Demo)
            .press("mark-all"),
        SessionStep::new(1900.0, NewsAction::Closed)
            .by(StepBy::Demo)
            .press("trigger"),
    ]
}

/// Under reduced motion the list is open with three notes still unread.
pub fn resting() -> NewsState {
    NewsState {
        is_open: true,
        read_ids: READ_AT_START.to_vec(),
    }
}

pub const LOOP_AFTER_MS: f64 = 2600.0;
