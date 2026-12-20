//! The dates of the timelines, written as date-fns writes them. Every time
//! is read against one fixed moment and written without a time zone, so
//! the server and the browser print the same labels.

use ndekoui_dioxus::date::CalendarDate;

const NOW: &str = "2026-11-12T15:00:00";

const MINUTES_PER_HOUR: i64 = 60;

const MINUTES_PER_DAY: i64 = 1440;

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

/// The day an ISO text starts with, `2026-11-12`.
fn day_of(iso: &str) -> Option<CalendarDate> {
    let day_text = iso.get(..10)?;
    CalendarDate::parse_iso(day_text)
}

fn month_name_of(day: CalendarDate) -> &'static str {
    let index = day.month() - 1;
    MONTH_NAMES[index as usize]
}

/// The clock of an ISO time, `14:20` for `2026-11-12T14:20:00`.
fn clock_of(iso: &str) -> &str {
    let clock = iso.get(11..16);
    clock.unwrap_or_default()
}

/// The minutes from midnight to the clock of an ISO time.
fn minute_of_day(iso: &str) -> i64 {
    let hours_text = iso.get(11..13).unwrap_or_default();
    let minutes_text = iso.get(14..16).unwrap_or_default();
    let hours: i64 = hours_text.parse().unwrap_or_default();
    let minutes: i64 = minutes_text.parse().unwrap_or_default();
    hours * MINUTES_PER_HOUR + minutes
}

/// A day as `MMM d, yyyy` writes it: `Oct 6, 2026`.
pub fn day_label_of(iso_day: &str) -> String {
    let Some(day) = day_of(iso_day) else {
        return iso_day.to_string();
    };
    let month_name = month_name_of(day);
    let short_month = &month_name[..3];
    let day_number = day.day();
    let year = day.year();
    format!("{short_month} {day_number}, {year}")
}

/// A time as `MMMM d, yyyy 'at' HH:mm` writes it:
/// `November 12, 2026 at 14:20`.
pub fn stamp_label_of(iso_time: &str) -> String {
    let Some(day) = day_of(iso_time) else {
        return iso_time.to_string();
    };
    let month_name = month_name_of(day);
    let day_number = day.day();
    let year = day.year();
    let clock = clock_of(iso_time);
    format!("{month_name} {day_number}, {year} at {clock}")
}

/// The whole minutes from `earlier` to `later`.
fn minutes_between(earlier: &str, later: &str) -> i64 {
    let Some(earlier_day) = day_of(earlier) else {
        return 0;
    };
    let Some(later_day) = day_of(later) else {
        return 0;
    };
    let days = later_day.days_since(earlier_day);
    let day_minutes = days * MINUTES_PER_DAY;
    let later_minute = minute_of_day(later);
    let earlier_minute = minute_of_day(earlier);
    let clock_minutes = later_minute - earlier_minute;
    day_minutes + clock_minutes
}

fn ago_of(count: i64, unit: &str) -> String {
    if count == 1 {
        return format!("1 {unit} ago");
    }
    format!("{count} {unit}s ago")
}

/// How long before the fixed moment a time is: `5 minutes ago`.
pub fn ago_label_of(iso_time: &str) -> String {
    let minutes = minutes_between(iso_time, NOW);
    if minutes < 1 {
        return "Just now".to_string();
    }
    if minutes < MINUTES_PER_HOUR {
        return ago_of(minutes, "minute");
    }
    if minutes < MINUTES_PER_DAY {
        let hours = minutes / MINUTES_PER_HOUR;
        return ago_of(hours, "hour");
    }
    let days = minutes / MINUTES_PER_DAY;
    ago_of(days, "day")
}
