use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::clock::clock_today;
use self::parts::settling_days::SETTLING_DAYS;
use crate::components::calendar_rac::Calendar;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A React Aria month to choose one day, today chosen at first.
#[component]
pub fn CalendarDatePicker01() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| Some(today));
    let class = cn(&[CARD, SETTLING_DAYS]);

    rsx! {
        Calendar {
            class,
            value: Some(date.into()),
            on_change: move |next| date.set(Some(next)),
            today,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
