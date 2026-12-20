use dioxus::prelude::*;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const WEEKS_BACK: i64 = 28;

/// A month to pick one day, four weeks back at first, and a button that
/// picks today.
#[component]
pub fn CalendarDatePicker15() -> Element {
    let today = use_hook(clock_today);
    let four_weeks_ago = today.add_days(-WEEKS_BACK);
    let mut month = use_signal(|| four_weeks_ago);
    let mut date = use_signal(|| DaySelection::Single(Some(four_weeks_ago)));
    let select_today = move |_: MouseEvent| {
        let current = clock_today();
        date.set(DaySelection::Single(Some(current)));
        month.set(current);
    };

    rsx! {
        div { class: CARD,
            AnimatedCalendar {
                today,
                mode: DayPickerMode::Single,
                selected: date(),
                on_select: move |next| date.set(next),
                month: month(),
                on_month_change: move |next| month.set(next),
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                class: "mt-2 mb-1",
                onclick: select_today,
                "Today"
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
