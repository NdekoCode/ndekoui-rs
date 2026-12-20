use dioxus::prelude::*;

use self::parts::index::{CalendarView, EventCalendar, use_event_list};
use self::parts::sample_events::build_sample_events;

/// One day on an hour grid where overlapping events sit side by side and a
/// click on a free slot plans a new one.
#[component]
pub fn EventCalendar04() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Day] }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
