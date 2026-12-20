use crate::date::{CalendarDate, WeekdayIndex};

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

const NARROW_WEEKDAY_NAMES: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];

pub fn month_name(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    MONTH_NAMES[index as usize]
}

pub fn weekday_name(weekday: WeekdayIndex) -> &'static str {
    let index = weekday % 7;
    WEEKDAY_NAMES[index as usize]
}

pub fn narrow_weekday_name(weekday: WeekdayIndex) -> &'static str {
    let index = weekday % 7;
    NARROW_WEEKDAY_NAMES[index as usize]
}

fn weekday_month_and_day(date: CalendarDate) -> String {
    let weekday = weekday_name(date.weekday());
    let month = month_name(date);
    let day = date.day();
    format!("{weekday}, {month} {day}")
}

pub fn full_date(date: CalendarDate) -> String {
    let start = weekday_month_and_day(date);
    let year = date.year();
    format!("{start}, {year}")
}

pub fn month_and_year(date: CalendarDate) -> String {
    let month = month_name(date);
    let year = date.year();
    format!("{month} {year}")
}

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
