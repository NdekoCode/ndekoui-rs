use leptos::prelude::*;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const WEEK_NUMBER: &str = "inline-flex size-9 items-center justify-center tabular-nums";

/// The week's number in a square as large as a day.
fn week_number_in_square(number: u32) -> AnyView {
    view! { <span class=WEEK_NUMBER>{number}</span> }.into_any()
}

/// A month of six weeks to pick one day, each week led by its number.
#[component]
pub fn CalendarDatePicker13() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Single
            selected=date
            on_select=move |next| date.set(next)
            class=CARD
            fixed_weeks=true
            show_week_number=true
            week_number_content=week_number_in_square
        />
    }
}
