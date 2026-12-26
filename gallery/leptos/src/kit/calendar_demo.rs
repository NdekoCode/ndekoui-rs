use leptos::prelude::*;
use ndekoui_leptos::date::{CalendarDate, use_today};
use ndekoui_leptos::day_picker::{DateRange, DayPickerMode, DaySelection};

use crate::components::ui::calendar::Calendar;

const RANGE_LENGTH_DAYS: i64 = 4;

#[component]
fn DayPickerPair(today: CalendarDate) -> impl IntoView {
    let day = RwSignal::new(DaySelection::Single(Some(today)));
    let range_end = today.add_days(RANGE_LENGTH_DAYS);
    let upcoming = DateRange::new(today, range_end);
    let range = RwSignal::new(DaySelection::Range(Some(upcoming)));

    view! {
        <div class="flex flex-wrap items-start justify-center gap-x-12 gap-y-6">
            <Calendar
                mode=DayPickerMode::Single
                today=today
                selected=day
                on_select=move |next| day.set(next)
            />
            <Calendar
                mode=DayPickerMode::Range
                today=today
                selected=range
                on_select=move |next| range.set(next)
            />
        </div>
    }
}

#[component]
pub fn CalendarDemo() -> impl IntoView {
    let today = use_today();
    move || match today.get() {
        Some(today) => view! { <DayPickerPair today=today /> }.into_any(),
        None => view! { <div class="h-80 w-full" aria-hidden="true"></div> }.into_any(),
    }
}

pub fn render() -> AnyView {
    view! { <CalendarDemo /> }.into_any()
}
