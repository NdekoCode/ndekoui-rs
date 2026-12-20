use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, DayPickerPart, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAND_DAY: &str = concat!(
    "relative before:absolute before:inset-x-0 before:inset-y-px ",
    "before:from-transparent before:from-50% before:to-primary/[0.08] before:to-50% ",
    "[&.range-start:not(.range-end)]:before:bg-linear-to-r [&.range-end:not(.range-start)]:before:bg-linear-to-l",
);

const ROUND_END: &str = "rounded-full group-[.range-start:not(.range-end)]:rounded-e-full group-[.range-end:not(.range-start)]:rounded-s-full";

/// Round ends joined by a band.
fn round_ends_with_band() -> Vec<(DayPickerPart, String)> {
    vec![
        (DayPickerPart::Day, BAND_DAY.to_string()),
        (DayPickerPart::DayButton, ROUND_END.to_string()),
    ]
}

fn three_days_from(today: CalendarDate) -> DaySelection {
    let end = today.add_days(3);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

/// A month to pick a range, whose round ends are joined by a band.
#[component]
pub fn CalendarDatePicker09() -> Element {
    let today = use_hook(clock_today);
    let mut range = use_signal(|| three_days_from(today));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Range,
            selected: range(),
            on_select: move |next| range.set(next),
            class: CARD,
            class_names: round_ends_with_band(),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
