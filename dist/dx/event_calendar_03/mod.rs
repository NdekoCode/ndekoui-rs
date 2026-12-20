use dioxus::prelude::*;

use self::parts::index::{CalendarView, EventCalendar, use_event_list};
use self::parts::sample_events::build_sample_events;

/// Seven days on an hour grid that opens on the morning, with all-day events
/// on top and a line at the current time.
#[component]
pub fn EventCalendar03() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Week] }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
