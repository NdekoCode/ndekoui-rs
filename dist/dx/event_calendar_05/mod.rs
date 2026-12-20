use dioxus::prelude::*;

use self::parts::index::{CalendarView, EventCalendar, use_event_list};
use self::parts::sample_events::build_sample_events;

/// Twelve compact months tinted by how busy each day is, with the picked day
/// listed beside them.
#[component]
pub fn EventCalendar05() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Year] }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
