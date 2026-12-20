//! Today from the clock, so the server draws the calendars around the day
//! as React's server render does.

use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::time::now_ms;

const MS_PER_DAY: f64 = 86_400_000.0;

/// Today, as the clock's day in UTC: the same on the server and in the
/// page, so the hydration agrees with the server's render.
pub fn clock_today() -> CalendarDate {
    let now = now_ms();
    let days = now / MS_PER_DAY;
    let whole_days = days.floor() as i64;
    CalendarDate::from_days_since_epoch(whole_days)
}
