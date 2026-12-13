use leptos::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

/// The next thirty days as a list grouped by day, with the time, title and
/// place of every event.
#[component]
pub fn EventCalendar06() -> impl IntoView {
    let list = use_event_list(build_sample_events);
    view! { <EventCalendar list=list views=vec![CalendarView::Agenda] /> }
}
