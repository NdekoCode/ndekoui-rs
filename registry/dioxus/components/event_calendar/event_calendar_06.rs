use dioxus::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

/// The next thirty days as a list grouped by day, with the time, title and
/// place of every event.
#[component]
pub fn EventCalendar06() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Agenda] }
    }
}
