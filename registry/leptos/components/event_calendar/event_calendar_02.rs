use leptos::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

/// A month of events where spans read as bars and timed events as a dot
/// with their time, and busy days fold into a list.
#[component]
pub fn EventCalendar02() -> impl IntoView {
    let list = use_event_list(build_sample_events);
    view! { <EventCalendar list=list views=vec![CalendarView::Month] /> }
}
