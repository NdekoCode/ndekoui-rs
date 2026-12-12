use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DateRange, DayPickerMode, DaySelection};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn three_days_from(today: CalendarDate) -> DaySelection {
    let end = today.add_days(3);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

/// A month to pick a range, from today to three days on at first.
#[component]
pub fn CalendarDatePicker05() -> impl IntoView {
    let today = clock_today();
    let range = RwSignal::new(three_days_from(today));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Range
            selected=range
            on_select=move |next| range.set(next)
            class=CARD
        />
    }
}
