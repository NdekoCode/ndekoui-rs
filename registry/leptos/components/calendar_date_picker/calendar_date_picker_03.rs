use leptos::prelude::*;
use ndekoui_leptos::aria_calendar::CalendarDate;
use ndekoui_leptos::cn;

use super::parts::clock::clock_today;
use super::parts::settling_days::SETTLING_DAYS;
use crate::components::ui::calendar_rac::RangeCalendar;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The booked days, as days after today.
const BOOKED_DAY_OFFSETS: [i64; 3] = [0, 14, 23];

const SUNDAY: u32 = 0;

const SATURDAY: u32 = 6;

/// Whether `date` falls on a weekend, as `isWeekend` reads it in en-US.
fn is_weekend(date: CalendarDate) -> bool {
    let weekday = date.weekday();
    let is_sunday = weekday == SUNDAY;
    let is_saturday = weekday == SATURDAY;
    is_sunday || is_saturday
}

/// Whether `date` is one of the booked days.
fn is_booked(date: CalendarDate, today: CalendarDate) -> bool {
    let offset = date.days_since(today);
    BOOKED_DAY_OFFSETS.contains(&offset)
}

/// A React Aria month to choose a range from today on, whose weekends and
/// booked days cannot be chosen.
#[component]
pub fn CalendarDatePicker03() -> impl IntoView {
    let today = clock_today();
    let class = cn(&[CARD, SETTLING_DAYS]);
    let is_date_unavailable = move |date: CalendarDate| {
        let is_on_weekend = is_weekend(date);
        let is_taken = is_booked(date, today);
        is_on_weekend || is_taken
    };

    view! {
        <RangeCalendar
            class=class
            is_date_unavailable=is_date_unavailable
            min_value=today
            today=today
        />
    }
}
