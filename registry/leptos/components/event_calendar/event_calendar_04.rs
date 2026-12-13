use leptos::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

/// One day on an hour grid where overlapping events sit side by side and a
/// click on a free slot plans a new one.
#[component]
pub fn EventCalendar04() -> impl IntoView {
    let list = use_event_list(build_sample_events);
    view! { <EventCalendar list=list views=vec![CalendarView::Day] /> }
}
