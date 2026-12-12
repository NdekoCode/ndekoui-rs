use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The planned days, around today.
fn planned_days(today: CalendarDate) -> DaySelection {
    let days = vec![
        today.add_days(-17),
        today.add_days(2),
        today.add_days(6),
        today.add_days(8),
    ];
    DaySelection::Multiple(days)
}

/// A month to pick several days, four planned at first.
#[component]
pub fn CalendarDatePicker07() -> impl IntoView {
    let today = clock_today();
    let days = RwSignal::new(planned_days(today));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Multiple
            selected=days
            on_select=move |next| days.set(next)
            class=CARD
        />
    }
}
