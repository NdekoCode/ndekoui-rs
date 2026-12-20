use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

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
pub fn CalendarDatePicker07() -> Element {
    let today = use_hook(clock_today);
    let mut days = use_signal(|| planned_days(today));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Multiple,
            selected: days(),
            on_select: move |next| days.set(next),
            class: CARD,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
