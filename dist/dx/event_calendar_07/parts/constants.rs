//! The sizes, hours, colours and views the calendar is built on.

use super::types::{CalendarView, EventColor, EventColorOption};

pub const EVENT_HEIGHT: i64 = 24;
pub const EVENT_GAP: i64 = 4;
pub const WEEK_CELLS_HEIGHT: f64 = 64.0;
pub const AGENDA_DAYS_TO_SHOW: i64 = 30;
pub const START_HOUR: i64 = 0;
pub const END_HOUR: i64 = 24;
pub const DEFAULT_START_HOUR: i64 = 9;
pub const DEFAULT_END_HOUR: i64 = 10;
/// The hour the week and day grids open on, so the morning shows without scrolling.
pub const SCROLL_TO_HOUR: i64 = 7;
pub const WEEK_STARTS_ON: u32 = 0;
/// Height of the scrolling time grid and agenda when the calendar sizes itself to its content.
pub const SCROLL_AREA_HEIGHT: &str = "34rem";

pub const DEFAULT_EVENT_COLOR: EventColor = EventColor::Info;

pub const EVENT_COLORS: &[EventColorOption] = &[
    EventColorOption {
        value: EventColor::Info,
        label: "Blue",
    },
    EventColorOption {
        value: EventColor::Primary,
        label: "Indigo",
    },
    EventColorOption {
        value: EventColor::Success,
        label: "Green",
    },
    EventColorOption {
        value: EventColor::Warning,
        label: "Amber",
    },
    EventColorOption {
        value: EventColor::Destructive,
        label: "Red",
    },
];

pub struct ViewOption {
    pub view: CalendarView,
    pub label: &'static str,
    pub shortcut: &'static str,
}

pub const VIEW_OPTIONS: &[ViewOption] = &[
    ViewOption {
        view: CalendarView::Day,
        label: "Day",
        shortcut: "D",
    },
    ViewOption {
        view: CalendarView::Week,
        label: "Week",
        shortcut: "W",
    },
    ViewOption {
        view: CalendarView::Month,
        label: "Month",
        shortcut: "M",
    },
    ViewOption {
        view: CalendarView::Year,
        label: "Year",
        shortcut: "Y",
    },
    ViewOption {
        view: CalendarView::Agenda,
        label: "Agenda",
        shortcut: "A",
    },
];

pub fn all_views() -> Vec<CalendarView> {
    VIEW_OPTIONS.iter().map(|option| option.view).collect()
}
