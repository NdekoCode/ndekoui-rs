use leptos::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

#[component]
pub fn EventCalendar06() -> impl IntoView {
    let list = use_event_list(build_sample_events);
    view! { <EventCalendar list=list views=vec![CalendarView::Agenda] /> }
}
