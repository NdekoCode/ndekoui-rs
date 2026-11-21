//! The calendar's demo, as `app/kit/_demos/forms-live.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::date::{CalendarDate, use_today};
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, DaySelection};

use crate::components::ui::calendar::Calendar;

/// The days the range spans after today.
const RANGE_LENGTH_DAYS: i64 = 4;

/// Today, and a range from today to four days later.
#[component]
fn DayPickerPair(today: CalendarDate) -> Element {
    let mut day = use_signal(|| DaySelection::Single(Some(today)));
    let mut range = use_signal(|| {
        let range_end = today.add_days(RANGE_LENGTH_DAYS);
        let upcoming = DateRange::new(today, range_end);
        DaySelection::Range(Some(upcoming))
    });

    rsx! {
        div { class: "flex flex-wrap items-start justify-center gap-x-12 gap-y-6",
            Calendar {
                mode: DayPickerMode::Single,
                today,
                selected: day(),
                on_select: move |next| day.set(next),
            }
            Calendar {
                mode: DayPickerMode::Range,
                today,
                selected: range(),
                on_select: move |next| range.set(next),
            }
        }
    }
}

/// Two calendars, drawn once mounted: dates, locales and time zones differ
/// between the prerendered page and the visitor.
#[component]
pub fn CalendarDemo() -> Element {
    let today = use_today();
    let Some(today) = today() else {
        return rsx! {
            div { class: "h-80 w-full", "aria-hidden": "true" }
        };
    };
    rsx! {
        DayPickerPair { today }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        CalendarDemo {}
    }
}
