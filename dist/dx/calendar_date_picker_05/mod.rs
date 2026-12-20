use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn three_days_from(today: CalendarDate) -> DaySelection {
    let end = today.add_days(3);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

/// A month to pick a range, from today to three days on at first.
#[component]
pub fn CalendarDatePicker05() -> Element {
    let today = use_hook(clock_today);
    let mut range = use_signal(|| three_days_from(today));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Range,
            selected: range(),
            on_select: move |next| range.set(next),
            class: CARD,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
