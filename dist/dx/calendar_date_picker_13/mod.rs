use dioxus::prelude::*;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection, WeekNumberContent};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const WEEK_NUMBER: &str = "inline-flex size-9 items-center justify-center tabular-nums";

/// The week's number in a square as large as a day.
fn week_number_in_square(number: u32) -> Element {
    rsx! {
        span { class: WEEK_NUMBER, "{number}" }
    }
}

/// A month of six weeks to pick one day, each week led by its number.
#[component]
pub fn CalendarDatePicker13() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Single,
            selected: date(),
            on_select: move |next| date.set(next),
            class: CARD,
            fixed_weeks: true,
            show_week_number: true,
            week_number_content: WeekNumberContent(week_number_in_square),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
