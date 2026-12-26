use leptos::prelude::*;
use ndekoui_leptos::day_picker::{DayPickerMode, DayPickerPart, DaySelection};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn navigation_on_the_right() -> Vec<(DayPickerPart, String)> {
    vec![
        (
            DayPickerPart::MonthCaption,
            "ms-2.5 me-20 justify-start".to_string(),
        ),
        (DayPickerPart::Nav, "justify-end".to_string()),
    ]
}

#[component]
pub fn CalendarDatePicker10() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Single
            selected=date
            on_select=move |next| date.set(next)
            class=CARD
            class_names=navigation_on_the_right()
        />
    }
}
