use dioxus::prelude::*;
use ndekoui_dioxus::day_picker::{DayPickerMode, DayPickerPart, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The month's name on the left, the buttons on the right.
fn navigation_on_the_right() -> Vec<(DayPickerPart, String)> {
    vec![
        (
            DayPickerPart::MonthCaption,
            "ms-2.5 me-20 justify-start".to_string(),
        ),
        (DayPickerPart::Nav, "justify-end".to_string()),
    ]
}

/// A month to pick one day, its buttons beside each other on the right.
#[component]
pub fn CalendarDatePicker10() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Single,
            selected: date(),
            on_select: move |next| date.set(next),
            class: CARD,
            class_names: navigation_on_the_right(),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
