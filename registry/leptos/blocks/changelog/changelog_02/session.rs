use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{ChangeKind, TypeFilter};
use super::groups::{entry_of, month_id_of};

#[derive(Clone, PartialEq)]
pub struct LogState {
    pub filter: TypeFilter,
    pub open_ids: Vec<&'static str>,
    pub copied_id: Option<&'static str>,
    pub jump_key: Option<String>,
    /// Counts the requests, so asking twice for the same place still scrolls.
    pub jump_request: u32,
}

#[derive(Clone, PartialEq)]
pub enum LogAction {
    FilterPicked { filter: TypeFilter },
    Toggled { id: &'static str },
    Copied { id: &'static str },
    CopyCleared,
    Jumped { key: String },
    Linked { id: &'static str },
}

type Step = SessionStep<LogState, LogAction>;

pub fn initial() -> LogState {
    LogState {
        filter: TypeFilter::All,
        open_ids: Vec::new(),
        copied_id: None,
        jump_key: None,
        jump_request: 0,
    }
}

pub fn month_key_of(month_id: &str) -> String {
    format!("month-{month_id}")
}

pub fn entry_key_of(entry_id: &str) -> String {
    format!("entry-{entry_id}")
}

/// Whether the demonstration presses the control that `prefix` and `id` name, such as
/// `copy-weekly-digest`.
pub fn is_pressed_on(pressed: Option<&str>, prefix: &str, id: &str) -> bool {
    let pressed_id = pressed.and_then(|control| control.strip_prefix(prefix));
    pressed_id == Some(id)
}

fn toggled(open_ids: &[&'static str], id: &'static str) -> Vec<&'static str> {
    if open_ids.contains(&id) {
        let others = open_ids.iter().filter(|open_id| **open_id != id);
        return others.copied().collect();
    }
    let mut next = open_ids.to_vec();
    next.push(id);
    next
}

fn linked(state: &LogState, id: &'static str) -> LogState {
    let entry = entry_of(id);
    let is_known = entry.is_some();
    if !is_known {
        return state.clone();
    }
    let others = state.open_ids.iter().filter(|open_id| **open_id != id);
    let mut open_ids: Vec<&'static str> = others.copied().collect();
    open_ids.push(id);
    LogState {
        filter: TypeFilter::All,
        open_ids,
        jump_key: Some(entry_key_of(id)),
        jump_request: state.jump_request + 1,
        ..state.clone()
    }
}

pub fn reducer(state: &LogState, action: &LogAction) -> LogState {
    match action {
        LogAction::FilterPicked { filter } => LogState {
            filter: *filter,
            ..state.clone()
        },
        LogAction::Toggled { id } => LogState {
            open_ids: toggled(&state.open_ids, id),
            ..state.clone()
        },
        LogAction::Copied { id } => LogState {
            copied_id: Some(*id),
            ..state.clone()
        },
        LogAction::CopyCleared => LogState {
            copied_id: None,
            ..state.clone()
        },
        LogAction::Jumped { key } => LogState {
            jump_key: Some(key.clone()),
            jump_request: state.jump_request + 1,
            ..state.clone()
        },
        LogAction::Linked { id } => linked(state, id),
    }
}

pub const COPIED_MS: u64 = 1600;

/// The press on August's month, `month-` and the month of `2026-08-26`.
const AUGUST_PRESS: &str = "month-2026-08";

/// The press on October's month, `month-` and the month of `2026-10-27`.
const OCTOBER_PRESS: &str = "month-2026-10";

/// Someone jumps to August, opens an entry and copies its link, narrows the list to the fixes,
/// comes back to everything and returns to the newest month.
pub fn script() -> Vec<Step> {
    let august = month_id_of("2026-08-26");
    let october = month_id_of("2026-10-27");
    let fixes = TypeFilter::Kind(ChangeKind::Fixed);
    vec![
        SessionStep::new(
            2000.0,
            LogAction::Jumped {
                key: month_key_of(august),
            },
        )
        .by(StepBy::Demo)
        .press(AUGUST_PRESS),
        SessionStep::new(
            2200.0,
            LogAction::Toggled {
                id: "weekly-digest",
            },
        )
        .by(StepBy::Demo)
        .press("toggle-weekly-digest"),
        SessionStep::new(
            1900.0,
            LogAction::Copied {
                id: "weekly-digest",
            },
        )
        .by(StepBy::Demo)
        .press("copy-weekly-digest"),
        SessionStep::new(2600.0, LogAction::FilterPicked { filter: fixes })
            .by(StepBy::Demo)
            .press("filter-fixed"),
        SessionStep::new(
            2600.0,
            LogAction::FilterPicked {
                filter: TypeFilter::All,
            },
        )
        .by(StepBy::Demo)
        .press("filter-all"),
        SessionStep::new(
            1200.0,
            LogAction::Jumped {
                key: month_key_of(october),
            },
        )
        .by(StepBy::Demo)
        .press(OCTOBER_PRESS),
    ]
}

/// Under reduced motion the newest month is on top with one entry open.
pub fn resting() -> LogState {
    LogState {
        open_ids: vec!["quiet-hours"],
        ..initial()
    }
}

pub const LOOP_AFTER_MS: f64 = 2800.0;
