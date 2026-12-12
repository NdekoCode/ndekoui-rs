use leptos::prelude::*;
use ndekoui_leptos::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_leptos::cn;

use super::parts::clock::clock_today;
use super::parts::settling_days::SETTLING_DAYS;
use crate::components::ui::calendar_rac::RangeCalendar;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn three_days_from(today: CalendarDate) -> CalendarRange {
    let end = today.add_days(3);
    CalendarRange::between(today, end)
}

/// A React Aria month to choose a range, from today to three days on at
/// first.
#[component]
pub fn CalendarDatePicker02() -> impl IntoView {
    let today = clock_today();
    let range = RwSignal::new(Some(three_days_from(today)));
    let class = cn(&[CARD, SETTLING_DAYS]);

    view! {
        <RangeCalendar
            class=class
            value=range
            on_change=move |next| range.set(Some(next))
            today=today
        />
    }
}
