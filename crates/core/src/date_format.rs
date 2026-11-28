//! Dates written as `Intl.DateTimeFormat` writes them for `en-US`, the
//! locale of ndekoui's demos: the parts React Aria labels its calendars
//! and date fields with. Each function names the `Intl` options it stands
//! for. Years run from 1; React Aria adds an era to earlier years, which
//! these functions do not write.
//!
//! ```
//! use ndekoui_core::date::CalendarDate;
//! use ndekoui_core::date_format::{full_date, month_and_year};
//!
//! let day = CalendarDate::new(2026, 11, 1).unwrap();
//! assert_eq!(full_date(day), "Sunday, November 1, 2026");
//! assert_eq!(month_and_year(day), "November 2026");
//! ```

use crate::date::{CalendarDate, WeekdayIndex};

/// Month names, January first.
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Weekday names, Sunday first.
const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Narrow weekday names, Sunday first.
const NARROW_WEEKDAY_NAMES: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];

/// `date`'s month name, `{ month: 'long' }`: `November`.
pub fn month_name(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    MONTH_NAMES[index as usize]
}

/// A weekday's name, `{ weekday: 'long' }`: `Sunday` for 0.
pub fn weekday_name(weekday: WeekdayIndex) -> &'static str {
    let index = weekday % 7;
    WEEKDAY_NAMES[index as usize]
}

/// A weekday's narrow name, `{ weekday: 'narrow' }`: `S` for 0.
pub fn narrow_weekday_name(weekday: WeekdayIndex) -> &'static str {
    let index = weekday % 7;
    NARROW_WEEKDAY_NAMES[index as usize]
}

/// `date` without its year, as the full date starts: `Sunday, November 1`.
fn weekday_month_and_day(date: CalendarDate) -> String {
    let weekday = weekday_name(date.weekday());
    let month = month_name(date);
    let day = date.day();
    format!("{weekday}, {month} {day}")
}

/// `date` in full, `{ weekday: 'long', month: 'long', day: 'numeric',
/// year: 'numeric' }`: `Sunday, November 1, 2026`.
pub fn full_date(date: CalendarDate) -> String {
    let start = weekday_month_and_day(date);
    let year = date.year();
    format!("{start}, {year}")
}

/// `date`'s month and year, `{ month: 'long', year: 'numeric' }`:
/// `November 2026`.
pub fn month_and_year(date: CalendarDate) -> String {
    let month = month_name(date);
    let year = date.year();
    format!("{month} {year}")
}

/// The two sides of a range of two different full dates, as React Aria
/// cuts `formatRangeToParts` at its last shared literal before the end.
/// Within a year the start leaves the year to the end: `Friday, November
/// 20` and `Tuesday, November 24, 2026`. Across years both are full.
pub fn full_date_range(start: CalendarDate, end: CalendarDate) -> (String, String) {
    let shares_year = start.year() == end.year();
    let start_text = if shares_year {
        weekday_month_and_day(start)
    } else {
        full_date(start)
    };
    let end_text = full_date(end);
    (start_text, end_text)
}
