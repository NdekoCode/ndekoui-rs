use gpui::{Rems, rems};

use super::types::{CalendarView, EventColor, EventColorOption};

pub const EVENT_HEIGHT: i64 = 24;
pub const EVENT_GAP: i64 = 4;
pub const WEEK_CELLS_HEIGHT: f64 = 64.0;
pub const AGENDA_DAYS_TO_SHOW: i64 = 30;
pub const START_HOUR: i64 = 0;
pub const END_HOUR: i64 = 24;
pub const DEFAULT_START_HOUR: i64 = 9;
pub const DEFAULT_END_HOUR: i64 = 10;
pub const SCROLL_TO_HOUR: i64 = 7;
pub const WEEK_STARTS_ON: u32 = 0;
pub const SCROLL_AREA_HEIGHT: Rems = rems(34.0);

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

#[derive(Clone)]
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
