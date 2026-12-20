use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, Matcher};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The days that cannot be booked: the past, today, the weekends and two
/// short closures in the weeks ahead.
fn closed_days(today: CalendarDate) -> Vec<Matcher> {
    let first_start = today.add_days(14);
    let first_end = today.add_days(16);
    let first_closure = DateRange::new(first_start, first_end);
    let second_start = today.add_days(23);
    let second_end = today.add_days(24);
    let second_closure = DateRange::new(second_start, second_end);
    vec![
        Matcher::Before(today),
        Matcher::Date(today),
        Matcher::DaysOfWeek(vec![0, 6]),
        Matcher::Range(first_closure),
        Matcher::Range(second_closure),
    ]
}

/// A month to pick a range that never holds a closed day: a range over one
/// starts again from the day clicked.
#[component]
pub fn CalendarDatePicker06() -> Element {
    let today = use_hook(clock_today);

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Range,
            disabled: closed_days(today),
            exclude_disabled: true,
            class: CARD,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
