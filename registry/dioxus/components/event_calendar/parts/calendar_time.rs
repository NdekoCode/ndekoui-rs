//! Times of the event calendar. A moment is milliseconds since 1970 on the
//! wall clock, with no time zone, as date-fns reads a local `Date`, and the
//! dates are written as date-fns' `format` writes them in English.

use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::time::{local_offset_ms, now_ms};

/// Milliseconds since 1970 on the wall clock.
pub type Moment = i64;

pub const MINUTE_MS: i64 = 60_000;
pub const HOUR_MS: i64 = 3_600_000;
pub const DAY_MS: i64 = 86_400_000;

const HOURS_PER_HALF_DAY: i64 = 12;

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

const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Now, as the local clock reads it, the way `new Date()` does: the
/// moments of this calendar are local wall-clock times.
pub fn now() -> Moment {
    let now = now_ms();
    let ahead = local_offset_ms(now);
    let local = now + ahead;
    local.floor() as i64
}

pub fn day_of(moment: Moment) -> CalendarDate {
    let days = moment.div_euclid(DAY_MS);
    CalendarDate::from_days_since_epoch(days)
}

/// Midnight at the start of `day`.
pub fn start_of(day: CalendarDate) -> Moment {
    let days = day.days_since_epoch();
    days * DAY_MS
}

pub fn start_of_day(moment: Moment) -> Moment {
    let day = day_of(moment);
    start_of(day)
}

/// The last millisecond of `day`, as date-fns' `endOfDay`.
pub fn end_of(day: CalendarDate) -> Moment {
    let next_day = day.add_days(1);
    let next_start = start_of(next_day);
    next_start - 1
}

fn time_of_day(moment: Moment) -> i64 {
    moment.rem_euclid(DAY_MS)
}

pub fn hours_of(moment: Moment) -> i64 {
    let time = time_of_day(moment);
    time / HOUR_MS
}

pub fn minutes_of(moment: Moment) -> i64 {
    let time = time_of_day(moment);
    let within_hour = time % HOUR_MS;
    within_hour / MINUTE_MS
}

/// `day` at `hours`:`minutes`.
pub fn at_time(day: CalendarDate, hours: i64, minutes: i64) -> Moment {
    let midnight = start_of(day);
    let hour_part = hours * HOUR_MS;
    let minute_part = minutes * MINUTE_MS;
    midnight + hour_part + minute_part
}

pub fn add_days(moment: Moment, days: i64) -> Moment {
    let shift = days * DAY_MS;
    moment + shift
}

/// The same time `months` months later, on the month's last day when it is
/// shorter, as date-fns' `addMonths`.
pub fn add_months(moment: Moment, months: i32) -> Moment {
    let day = day_of(moment);
    let moved_day = day.add_months(months);
    let midnight = start_of(moved_day);
    midnight + time_of_day(moment)
}

pub fn add_years(moment: Moment, years: i32) -> Moment {
    let day = day_of(moment);
    let moved_day = day.add_years(years);
    let midnight = start_of(moved_day);
    midnight + time_of_day(moment)
}

pub fn is_same_day(first: Moment, second: Moment) -> bool {
    day_of(first) == day_of(second)
}

pub fn is_today(moment: Moment) -> bool {
    is_same_day(moment, now())
}

/// Whether `moment` is before now, as date-fns' `isPast`.
pub fn is_past(moment: Moment) -> bool {
    moment < now()
}

/// Days from today to the day of `moment`: 1 for tomorrow.
pub fn days_from_today(moment: Moment) -> i64 {
    let today = day_of(now());
    let day = day_of(moment);
    day.days_since(today)
}

/// The week number, for weeks that start on Sunday with the week of 1
/// January as the first, as date-fns' `getWeek`.
pub fn week_number_of(moment: Moment) -> i64 {
    let day = day_of(moment);
    let week_start = day.start_of_week(0);
    let next_year = day.year() + 1;
    let next_new_year = CalendarDate::new(next_year, 1, 1);
    if let Some(next_new_year) = next_new_year {
        let next_first_week = next_new_year.start_of_week(0);
        if next_first_week <= day {
            return 1;
        }
    }
    let new_year = day.start_of_year();
    let first_week = new_year.start_of_week(0);
    let days = week_start.days_since(first_week);
    days / 7 + 1
}

fn month_index_of(day: CalendarDate) -> usize {
    let month = day.month() as usize;
    month - 1
}

/// `MMMM`: December.
pub fn month_name(moment: Moment) -> &'static str {
    let index = month_index_of(day_of(moment));
    MONTH_NAMES[index]
}

/// `MMM`: Dec.
pub fn short_month_name(moment: Moment) -> &'static str {
    let name = month_name(moment);
    &name[..3]
}

/// `EEEE`: Sunday.
pub fn weekday_name(moment: Moment) -> &'static str {
    let weekday = day_of(moment).weekday() as usize;
    WEEKDAY_NAMES[weekday]
}

/// `EEE`: Sun.
pub fn short_weekday_name(moment: Moment) -> &'static str {
    let name = weekday_name(moment);
    &name[..3]
}

/// `EEEEE`: S.
pub fn narrow_weekday_name(moment: Moment) -> &'static str {
    let name = weekday_name(moment);
    &name[..1]
}

/// `d`: 13.
pub fn day_number(moment: Moment) -> String {
    let day = day_of(moment).day();
    day.to_string()
}

/// `yyyy`: 2026.
pub fn year_text(moment: Moment) -> String {
    let year = day_of(moment).year();
    year.to_string()
}

/// `yyyy-MM`.
pub fn month_key_of(moment: Moment) -> String {
    day_of(moment).month_id()
}

fn twelve_hour_of(moment: Moment) -> i64 {
    let hours = hours_of(moment);
    let on_dial = hours % HOURS_PER_HALF_DAY;
    if on_dial == 0 {
        return HOURS_PER_HALF_DAY;
    }
    on_dial
}

fn meridiem_of(moment: Moment) -> &'static str {
    let hours = hours_of(moment);
    if hours < HOURS_PER_HALF_DAY {
        return "AM";
    }
    "PM"
}

/// `h a`: 9 AM.
pub fn hour_label(moment: Moment) -> String {
    let hour = twelve_hour_of(moment);
    let meridiem = meridiem_of(moment);
    format!("{hour} {meridiem}")
}

/// `h:mm a`: 9:30 AM.
pub fn time_label(moment: Moment) -> String {
    let hour = twelve_hour_of(moment);
    let minutes = minutes_of(moment);
    let meridiem = meridiem_of(moment);
    format!("{hour}:{minutes:02} {meridiem}")
}

/// `ha` or `h:mma` in lower case: 9am, 9:30am.
pub fn compact_clock_label(moment: Moment) -> String {
    let hour = twelve_hour_of(moment);
    let minutes = minutes_of(moment);
    let meridiem = meridiem_of(moment).to_lowercase();
    if minutes == 0 {
        return format!("{hour}{meridiem}");
    }
    format!("{hour}:{minutes:02}{meridiem}")
}

/// `MMM d`: Dec 13.
pub fn month_day(moment: Moment) -> String {
    let month = short_month_name(moment);
    let day = day_number(moment);
    format!("{month} {day}")
}

/// `MMMM d`: December 13.
pub fn long_month_day(moment: Moment) -> String {
    let month = month_name(moment);
    let day = day_number(moment);
    format!("{month} {day}")
}

/// `MMM d, yyyy`: Dec 13, 2026.
pub fn month_day_year(moment: Moment) -> String {
    let month_day = month_day(moment);
    let year = year_text(moment);
    format!("{month_day}, {year}")
}

/// `d, yyyy`: 13, 2026.
pub fn day_year(moment: Moment) -> String {
    let day = day_number(moment);
    let year = year_text(moment);
    format!("{day}, {year}")
}

/// `MMMM yyyy`: December 2026.
pub fn month_year(moment: Moment) -> String {
    let month = month_name(moment);
    let year = year_text(moment);
    format!("{month} {year}")
}

/// `MMM yyyy`: Dec 2026.
pub fn short_month_year(moment: Moment) -> String {
    let month = short_month_name(moment);
    let year = year_text(moment);
    format!("{month} {year}")
}

/// `EEEE, MMMM d`: Sunday, December 13.
pub fn weekday_month_day(moment: Moment) -> String {
    let weekday = weekday_name(moment);
    let month_day = long_month_day(moment);
    format!("{weekday}, {month_day}")
}

/// `EEEE, MMMM d, yyyy`: Sunday, December 13, 2026.
pub fn full_date(moment: Moment) -> String {
    let weekday_month_day = weekday_month_day(moment);
    let year = year_text(moment);
    format!("{weekday_month_day}, {year}")
}

/// `EEE, MMM d`: Sun, Dec 13.
pub fn short_weekday_month_day(moment: Moment) -> String {
    let weekday = short_weekday_name(moment);
    let month_day = month_day(moment);
    format!("{weekday}, {month_day}")
}

/// `MMM d, h:mm a`: Dec 13, 9:30 AM.
pub fn month_day_time(moment: Moment) -> String {
    let month_day = month_day(moment);
    let time = time_label(moment);
    format!("{month_day}, {time}")
}

fn ordinal_suffix_of(day: u32) -> &'static str {
    let last_two = day % 100;
    let is_teen = (11..=13).contains(&last_two);
    if is_teen {
        return "th";
    }
    match day % 10 {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    }
}

/// `PPP`: December 13th, 2026.
pub fn long_date(moment: Moment) -> String {
    let month = month_name(moment);
    let day = day_of(moment).day();
    let suffix = ordinal_suffix_of(day);
    let year = year_text(moment);
    format!("{month} {day}{suffix}, {year}")
}
