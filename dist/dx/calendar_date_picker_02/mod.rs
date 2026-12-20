use dioxus::prelude::*;
use ndekoui_dioxus::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_dioxus::cn;

use self::parts::clock::clock_today;
use self::parts::settling_days::SETTLING_DAYS;
use crate::components::calendar_rac::RangeCalendar;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn three_days_from(today: CalendarDate) -> CalendarRange {
    let end = today.add_days(3);
    CalendarRange::between(today, end)
}

/// A React Aria month to choose a range, from today to three days on at
/// first.
#[component]
pub fn CalendarDatePicker02() -> Element {
    let today = use_hook(clock_today);
    let mut range = use_signal(|| Some(three_days_from(today)));
    let class = cn(&[CARD, SETTLING_DAYS]);

    rsx! {
        RangeCalendar {
            class,
            value: Some(range.into()),
            on_change: move |next| range.set(Some(next)),
            today,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
