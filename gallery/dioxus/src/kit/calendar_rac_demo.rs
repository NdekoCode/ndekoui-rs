use dioxus::prelude::*;
use ndekoui_dioxus::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_dioxus::date::use_today;

use crate::components::ui::calendar_rac::{Calendar, RangeCalendar};

const RANGE_LENGTH_DAYS: i64 = 4;

#[component]
fn AriaCalendarPair(today: CalendarDate) -> Element {
    let mut date = use_signal(|| Some(today));
    let mut range = use_signal(|| {
        let range_end = today.add_days(RANGE_LENGTH_DAYS);
        let upcoming = CalendarRange::between(today, range_end);
        Some(upcoming)
    });

    rsx! {
        div { class: "flex flex-wrap items-start justify-center gap-x-12 gap-y-6",
            Calendar {
                aria_label: "Due date",
                value: Some(date.into()),
                on_change: move |next| date.set(Some(next)),
            }
            RangeCalendar {
                aria_label: "Sprint dates",
                value: Some(range.into()),
                on_change: move |next| range.set(Some(next)),
            }
        }
    }
}

#[component]
pub fn CalendarRacDemo() -> Element {
    let today = use_today();
    let Some(today) = today() else {
        return rsx! {
            div { class: "h-80 w-full", "aria-hidden": "true" }
        };
    };
    rsx! {
        AriaCalendarPair { today }
    }
}

pub fn render() -> Element {
    rsx! {
        CalendarRacDemo {}
    }
}
