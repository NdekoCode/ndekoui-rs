//! The texts react-day-picker writes with its default locale, `en-US`, as
//! date-fns formats them: the caption, the day numbers, the weekday heads
//! and the labels screen readers hear.
//!
//! Ported from `react-day-picker` 9.14.0, MIT License, Copyright (c)
//! 2014-2025 Giampaolo Bellavite and contributors. THIRD_PARTY_NOTICES.md
//! holds the full notice.

use crate::date::{CalendarDate, year_digits};

/// The locale react-day-picker writes in `lang`.
pub const LOCALE_CODE: &str = "en-US";
/// The label of the navigation bar.
pub const LABEL_NAV: &str = "Navigation bar";
/// The label of the previous button.
pub const LABEL_PREVIOUS: &str = "Go to the Previous Month";
/// The label of the next button.
pub const LABEL_NEXT: &str = "Go to the Next Month";
/// The label of the week numbers' head.
pub const LABEL_WEEK_NUMBER_HEADER: &str = "Week Number";
/// The label of a caption's month dropdown.
pub const LABEL_MONTH_DROPDOWN: &str = "Choose the Month";
/// The label of a caption's year dropdown.
pub const LABEL_YEAR_DROPDOWN: &str = "Choose the Year";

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

const SHORT_WEEKDAY_NAMES: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

fn month_name(date: CalendarDate) -> &'static str {
    let index = date.month() as usize - 1;
    MONTH_NAMES[index]
}

fn weekday_name(date: CalendarDate) -> &'static str {
    let index = date.weekday() as usize;
    WEEKDAY_NAMES[index]
}

/// The year as date-fns' `y` writes it: the year of its era, unpadded.
fn era_year(date: CalendarDate) -> i32 {
    let year = date.year();
    let is_common_era = year > 0;
    if is_common_era {
        return year;
    }
    1 - year
}

/// The English ordinal suffix of a day of the month, as date-fns' `do`
/// writes it: `1st`, `2nd`, `3rd`, `4th`, `11th`, `22nd`.
fn ordinal_suffix(number: u32) -> &'static str {
    let last_two = number % 100;
    let is_teen = (11..=13).contains(&last_two);
    if is_teen {
        return "th";
    }
    let last = number % 10;
    match last {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    }
}

/// The long date with the day as an ordinal, as date-fns' `PPP` writes it
/// in `en-US`: `November 20th, 2026`.
pub fn format_long_date(date: CalendarDate) -> String {
    let month = month_name(date);
    let day = date.day();
    let suffix = ordinal_suffix(day);
    let year = era_year(date);
    format!("{month} {day}{suffix}, {year}")
}

/// The long date with the day as an ordinal, as date-fns' `PPPP` writes it
/// in `en-US`: `Friday, November 20th, 2026`.
fn long_date(date: CalendarDate) -> String {
    let weekday = weekday_name(date);
    let date_text = format_long_date(date);
    format!("{weekday}, {date_text}")
}

/// The caption of a month, as `formatCaption` writes it (`LLLL y`):
/// `November 2026`.
pub fn format_caption(month: CalendarDate) -> String {
    let name = month_name(month);
    let year = era_year(month);
    format!("{name} {year}")
}

/// The label of a month's grid, as `labelGrid` writes it (`LLLL yyyy`):
/// `November 2026`.
pub fn label_grid(month: CalendarDate) -> String {
    let name = month_name(month);
    let year = year_digits(era_year(month));
    format!("{name} {year}")
}

/// A month in a caption's dropdowns, as `formatMonthDropdown` writes it
/// (`LLLL`): `November`.
pub fn format_month_dropdown(month: CalendarDate) -> &'static str {
    month_name(month)
}

/// A year in a caption's dropdowns, as `formatYearDropdown` writes it
/// (`yyyy`): `2026`.
pub fn format_year_dropdown(year: CalendarDate) -> String {
    let era = era_year(year);
    year_digits(era)
}

/// The number a day's button shows, as `formatDay` writes it: `20`.
pub fn format_day(date: CalendarDate) -> String {
    date.day().to_string()
}

/// The head of a weekday's column, as `formatWeekdayName` writes it
/// (`cccccc`): `Fr`.
pub fn format_weekday_name(date: CalendarDate) -> &'static str {
    let index = date.weekday() as usize;
    SHORT_WEEKDAY_NAMES[index]
}

/// The label of a weekday's column, as `labelWeekday` writes it (`cccc`):
/// `Friday`.
pub fn label_weekday(date: CalendarDate) -> &'static str {
    weekday_name(date)
}

/// The label of a day's button, as `labelDayButton` writes it:
/// `Today, Friday, November 20th, 2026, selected`.
pub fn label_day_button(date: CalendarDate, is_today: bool, is_selected: bool) -> String {
    let mut label = long_date(date);
    if is_today {
        label = format!("Today, {label}");
    }
    if is_selected {
        label = format!("{label}, selected");
    }
    label
}

/// The label of a day's cell in a picker without a mode, as `labelGridcell`
/// writes it: `Today, Friday, November 20th, 2026`.
pub fn label_gridcell(date: CalendarDate, is_today: bool) -> String {
    let label = long_date(date);
    if is_today {
        return format!("Today, {label}");
    }
    label
}

/// The number of a week, as `formatWeekNumber` writes it: two digits at
/// least, `07`.
pub fn format_week_number(number: u32) -> String {
    format!("{number:02}")
}

/// The label of a week's number, as `labelWeekNumber` writes it: `Week 7`.
pub fn label_week_number(number: u32) -> String {
    format!("Week {number}")
}
