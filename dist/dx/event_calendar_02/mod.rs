use dioxus::prelude::*;

use self::parts::index::{CalendarView, EventCalendar, use_event_list};
use self::parts::sample_events::build_sample_events;

/// A month of events where spans read as bars and timed events as a dot
/// with their time, and busy days fold into a list.
#[component]
pub fn EventCalendar02() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list, views: vec![CalendarView::Month] }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
