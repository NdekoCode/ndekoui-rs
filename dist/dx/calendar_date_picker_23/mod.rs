use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, DayPickerPart, DaySelection};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SEPARATED_MONTH: &str = concat!(
    "relative before:absolute before:bg-border first-of-type:before:hidden ",
    "max-md:before:inset-x-2 max-md:before:-top-4 max-md:before:h-(--hairline) ",
    "md:before:inset-y-2 md:before:-left-4 md:before:w-(--hairline)",
);

/// Three months that wrap, a hairline between them.
fn three_months() -> Vec<(DayPickerPart, String)> {
    vec![
        (
            DayPickerPart::Months,
            "flex-row flex-wrap justify-center gap-x-8 gap-y-4".to_string(),
        ),
        (DayPickerPart::Month, SEPARATED_MONTH.to_string()),
    ]
}

fn next_forty_eight_days(today: CalendarDate) -> DaySelection {
    let end = today.add_days(48);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

/// Three months to pick a range that spans them, turned three by three.
#[component]
pub fn CalendarDatePicker23() -> Element {
    let today = use_hook(clock_today);
    let mut range = use_signal(|| next_forty_eight_days(today));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Range,
            selected: range(),
            on_select: move |next| range.set(next),
            number_of_months: 3_u32,
            paged_navigation: true,
            show_outside_days: false,
            class: CARD,
            class_names: three_months(),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
