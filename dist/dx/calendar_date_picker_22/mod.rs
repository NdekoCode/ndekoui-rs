use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, DayPickerPart, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SEPARATED_MONTH: &str = concat!(
    "relative before:absolute before:bg-border first-of-type:before:hidden ",
    "max-sm:before:inset-x-2 max-sm:before:-top-4 max-sm:before:h-(--hairline) ",
    "sm:before:inset-y-2 sm:before:-left-4 sm:before:w-(--hairline)",
);

/// Two months apart, a hairline between them.
fn two_months() -> Vec<(DayPickerPart, String)> {
    vec![
        (DayPickerPart::Months, "gap-8".to_string()),
        (DayPickerPart::Month, SEPARATED_MONTH.to_string()),
    ]
}

fn next_twenty_five_days(today: CalendarDate) -> DaySelection {
    let end = today.add_days(25);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

/// Two months side by side to pick a range that spans them, turned two by
/// two.
#[component]
pub fn CalendarDatePicker22() -> Element {
    let today = use_hook(clock_today);
    let mut range = use_signal(|| next_twenty_five_days(today));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Range,
            selected: range(),
            on_select: move |next| range.set(next),
            number_of_months: 2_u32,
            paged_navigation: true,
            show_outside_days: false,
            class: CARD,
            class_names: two_months(),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
