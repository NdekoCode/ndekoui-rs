use dioxus::prelude::*;

use self::parts::index::{CalendarView, EventCalendar, use_event_list};
use self::parts::sample_events::build_sample_events;

#[component]
pub fn EventCalendar05() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Year] }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
