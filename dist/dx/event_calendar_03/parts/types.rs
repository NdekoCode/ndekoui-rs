//! The views, colours and events the calendar works with.

use super::calendar_time::Moment;
use super::constants::{EVENT_COLORS, VIEW_OPTIONS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarView {
    Day,
    Week,
    Month,
    Year,
    Agenda,
}

impl CalendarView {
    pub fn name(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
            Self::Agenda => "agenda",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let option = VIEW_OPTIONS
            .iter()
            .find(|option| option.view.name() == name);
        option.map(|option| option.view)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventColor {
    Primary,
    Info,
    Success,
    Warning,
    Destructive,
}

impl EventColor {
    /// The theme token of the colour.
    pub fn token(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Destructive => "destructive",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        let option = EVENT_COLORS
            .iter()
            .find(|option| option.value.token() == token);
        option.map(|option| option.value)
    }
}

#[derive(PartialEq)]
pub struct EventColorOption {
    pub value: EventColor,
    pub label: &'static str,
}

/// An event; empty `description` and `location` stand for none.
#[derive(Clone, Debug, PartialEq)]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub description: String,
    pub start: Moment,
    pub end: Moment,
    pub all_day: bool,
    pub color: EventColor,
    pub location: String,
}
