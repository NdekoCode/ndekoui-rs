use crate::date::{CalendarDate, year_digits};

pub const LOCALE_CODE: &str = "en-US";
pub const LABEL_NAV: &str = "Navigation bar";
pub const LABEL_PREVIOUS: &str = "Go to the Previous Month";
pub const LABEL_NEXT: &str = "Go to the Next Month";
pub const LABEL_WEEK_NUMBER_HEADER: &str = "Week Number";
pub const LABEL_MONTH_DROPDOWN: &str = "Choose the Month";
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

fn era_year(date: CalendarDate) -> i32 {
    let year = date.year();
    let is_common_era = year > 0;
    if is_common_era {
        return year;
    }
    1 - year
}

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

pub fn format_long_date(date: CalendarDate) -> String {
    let month = month_name(date);
    let day = date.day();
    let suffix = ordinal_suffix(day);
    let year = era_year(date);
    format!("{month} {day}{suffix}, {year}")
}

fn long_date(date: CalendarDate) -> String {
    let weekday = weekday_name(date);
    let date_text = format_long_date(date);
    format!("{weekday}, {date_text}")
}

pub fn format_caption(month: CalendarDate) -> String {
    let name = month_name(month);
    let year = era_year(month);
    format!("{name} {year}")
}

pub fn label_grid(month: CalendarDate) -> String {
    let name = month_name(month);
    let year = year_digits(era_year(month));
    format!("{name} {year}")
}

pub fn format_month_dropdown(month: CalendarDate) -> &'static str {
    month_name(month)
}

pub fn format_year_dropdown(year: CalendarDate) -> String {
    let era = era_year(year);
    year_digits(era)
}

pub fn format_day(date: CalendarDate) -> String {
    date.day().to_string()
}

pub fn format_weekday_name(date: CalendarDate) -> &'static str {
    let index = date.weekday() as usize;
    SHORT_WEEKDAY_NAMES[index]
}

pub fn label_weekday(date: CalendarDate) -> &'static str {
    weekday_name(date)
}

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

pub fn label_gridcell(date: CalendarDate, is_today: bool) -> String {
    let label = long_date(date);
    if is_today {
        return format!("Today, {label}");
    }
    label
}

pub fn format_week_number(number: u32) -> String {
    format!("{number:02}")
}

pub fn label_week_number(number: u32) -> String {
    format!("Week {number}")
}
