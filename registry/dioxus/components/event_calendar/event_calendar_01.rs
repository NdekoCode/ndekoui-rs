use dioxus::prelude::*;

use super::parts::index::{EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

/// Day, week, month, year and agenda views behind a segmented switch, with
/// events edited in one dialog.
#[component]
pub fn EventCalendar01() -> Element {
    let list = use_event_list(build_sample_events);
    rsx! {
        EventCalendar { list }
    }
}
