use leptos::prelude::*;
use ndekoui_leptos::day_picker::{DayPickerMode, DayPickerPart, DaySelection};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn round_days() -> Vec<(DayPickerPart, String)> {
    vec![(DayPickerPart::DayButton, "rounded-full".to_string())]
}

/// A month to pick one day, with round days.
#[component]
pub fn CalendarDatePicker08() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Single
            selected=date
            on_select=move |next| date.set(next)
            class=CARD
            class_names=round_days()
        />
    }
}
