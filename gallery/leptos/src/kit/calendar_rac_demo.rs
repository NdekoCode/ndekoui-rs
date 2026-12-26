use leptos::prelude::*;
use ndekoui_leptos::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_leptos::date::use_today;

use crate::components::ui::calendar_rac::{Calendar, RangeCalendar};

const RANGE_LENGTH_DAYS: i64 = 4;

#[component]
fn AriaCalendarPair(today: CalendarDate) -> impl IntoView {
    let date = RwSignal::new(Some(today));
    let range_end = today.add_days(RANGE_LENGTH_DAYS);
    let upcoming = CalendarRange::between(today, range_end);
    let range = RwSignal::new(Some(upcoming));

    view! {
        <div class="flex flex-wrap items-start justify-center gap-x-12 gap-y-6">
            <Calendar aria_label="Due date" value=date on_change=move |next| date.set(Some(next)) />
            <RangeCalendar
                aria_label="Sprint dates"
                value=range
                on_change=move |next| range.set(Some(next))
            />
        </div>
    }
}

#[component]
pub fn CalendarRacDemo() -> impl IntoView {
    let today = use_today();
    move || match today.get() {
        Some(today) => view! { <AriaCalendarPair today=today /> }.into_any(),
        None => view! { <div class="h-80 w-full" aria-hidden="true"></div> }.into_any(),
    }
}

pub fn render() -> AnyView {
    view! { <CalendarRacDemo /> }.into_any()
}
