use dioxus::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

/// Twelve compact months tinted by how busy each day is, with the picked day
/// listed beside them.
#[component]
pub fn EventCalendar05() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Year] }
    }
}
