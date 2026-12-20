use std::ops::Range;

use ndekoui_dioxus::date::CalendarDate;

/// The previews read every time against one fixed moment, so the server and
/// the browser print the same labels.
pub const NOW: &str = "2026-11-05T11:00:00";

const MINUTES_PER_HOUR: i64 = 60;

const MINUTES_PER_DAY: i64 = 24 * MINUTES_PER_HOUR;

/// `2026-11-05`, the date at the start of an ISO text.
const DATE_LENGTH: usize = 10;

const HOUR_DIGITS: Range<usize> = 11..13;

const MINUTE_DIGITS: Range<usize> = 14..16;

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const SHORT_WEEKDAY_NAMES: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// A local date and time, as `parseISO` reads `2026-11-05T09:31:00` or
/// `2026-11-07`.
#[derive(Clone, Copy)]
struct Moment {
    date: CalendarDate,
    hour: u32,
    minute: u32,
}

/// The two digits of `iso` at `digits`: 0 for a text with no time, which
/// `parseISO` reads as midnight.
fn number_at(iso: &str, digits: Range<usize>) -> u32 {
    let Some(text) = iso.get(digits) else {
        return 0;
    };
    text.parse().unwrap_or(0)
}

fn moment_of(iso: &str) -> Option<Moment> {
    let date_text = iso.get(..DATE_LENGTH)?;
    let date = CalendarDate::parse_iso(date_text)?;
    let hour = number_at(iso, HOUR_DIGITS);
    let minute = number_at(iso, MINUTE_DIGITS);
    Some(Moment { date, hour, minute })
}

fn minutes_of_day(moment: Moment) -> i64 {
    let hour = i64::from(moment.hour);
    let minute = i64::from(moment.minute);
    let hour_minutes = hour * MINUTES_PER_HOUR;
    hour_minutes + minute
}

fn minutes_from(earlier: Moment, later: Moment) -> i64 {
    let days = later.date.days_since(earlier.date);
    let later_minutes = minutes_of_day(later);
    let earlier_minutes = minutes_of_day(earlier);
    let day_minutes = days * MINUTES_PER_DAY;
    let clock_minutes = later_minutes - earlier_minutes;
    day_minutes + clock_minutes
}

/// `differenceInMinutes(later, earlier)` for two ISO texts.
pub fn minutes_between(later: &str, earlier: &str) -> Option<i64> {
    let later = moment_of(later)?;
    let earlier = moment_of(earlier)?;
    let minutes = minutes_from(earlier, later);
    Some(minutes)
}

fn short_month_of(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    SHORT_MONTH_NAMES[index as usize]
}

/// `MMM d`: `Nov 5`.
fn month_day_of(date: CalendarDate) -> String {
    let month = short_month_of(date);
    let day = date.day();
    format!("{month} {day}")
}

/// `HH:mm`: `09:31`.
fn clock_text_of(moment: Moment) -> String {
    let hour = moment.hour;
    let minute = moment.minute;
    format!("{hour:02}:{minute:02}")
}

fn days_before_now(moment: Moment) -> Option<i64> {
    let now = moment_of(NOW)?;
    let days = now.date.days_since(moment.date);
    Some(days)
}

fn relative_label_of(moment: Moment) -> Option<String> {
    let now = moment_of(NOW)?;
    let minutes = minutes_from(moment, now);
    if minutes < 1 {
        return Some("Just now".to_string());
    }
    if minutes < MINUTES_PER_HOUR {
        return Some(format!("{minutes}m ago"));
    }
    let days = now.date.days_since(moment.date);
    if days == 0 {
        let hours = minutes / MINUTES_PER_HOUR;
        return Some(format!("{hours}h ago"));
    }
    if days == 1 {
        return Some("Yesterday".to_string());
    }
    let date = month_day_of(moment.date);
    Some(date)
}

pub fn relative_time_of(iso: &str) -> String {
    let moment = moment_of(iso);
    let label = moment.and_then(relative_label_of);
    label.unwrap_or_default()
}

/// `EEE, MMM d 'at' HH:mm`: `Thu, Nov 5 at 09:31`.
pub fn exact_time_of(iso: &str) -> String {
    let Some(moment) = moment_of(iso) else {
        return String::new();
    };
    let weekday = SHORT_WEEKDAY_NAMES[moment.date.weekday() as usize];
    let date = month_day_of(moment.date);
    let clock = clock_text_of(moment);
    format!("{weekday}, {date} at {clock}")
}

pub fn clock_of(iso: &str) -> String {
    let Some(moment) = moment_of(iso) else {
        return String::new();
    };
    clock_text_of(moment)
}

pub fn day_key_of(iso: &str) -> String {
    let key = iso.get(..DATE_LENGTH).unwrap_or(iso);
    key.to_string()
}

fn day_label_at(moment: Moment) -> Option<String> {
    let days = days_before_now(moment)?;
    if days == 0 {
        return Some("Today".to_string());
    }
    if days == 1 {
        return Some("Yesterday".to_string());
    }
    let weekday = WEEKDAY_NAMES[moment.date.weekday() as usize];
    let date = month_day_of(moment.date);
    Some(format!("{weekday}, {date}"))
}

/// `Today`, `Yesterday`, or `EEEE, MMM d`: `Tuesday, Nov 3`.
pub fn day_label_of(iso: &str) -> String {
    let moment = moment_of(iso);
    let label = moment.and_then(day_label_at);
    label.unwrap_or_default()
}

pub fn short_date_of(iso: &str) -> String {
    let Some(moment) = moment_of(iso) else {
        return String::new();
    };
    month_day_of(moment.date)
}

pub fn duration_label_of(minutes: usize) -> String {
    let per_hour = MINUTES_PER_HOUR as usize;
    let hours = minutes / per_hour;
    let rest = minutes % per_hour;
    if hours == 0 {
        return format!("{rest}m");
    }
    if rest == 0 {
        return format!("{hours}h");
    }
    format!("{hours}h {rest}m")
}

pub fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("{count} {singular}");
    }
    format!("{count} {plural}")
}
