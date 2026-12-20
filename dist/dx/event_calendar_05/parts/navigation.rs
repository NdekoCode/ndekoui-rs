//! Moving through the periods of the calendar, and naming them.

use super::calendar_time::{
    Moment, add_days, add_months, add_years, day_number, day_of, day_year, days_from_today,
    full_date, month_day, month_day_year, month_key_of, month_year, short_month_year,
    short_weekday_month_day, start_of, week_number_of, year_text,
};
use super::constants::{AGENDA_DAYS_TO_SHOW, WEEK_STARTS_ON};
use super::types::CalendarView;

const DAYS_PER_WEEK: i64 = 7;

/// `yyyy-MM-dd`: a local calendar day as a key.
pub fn day_key_of(moment: Moment) -> String {
    day_of(moment).iso_string()
}

pub fn shift_date(date: Moment, view: CalendarView, step: i64) -> Moment {
    let months = step as i32;
    match view {
        CalendarView::Year => add_years(date, months),
        CalendarView::Month => add_months(date, months),
        CalendarView::Week => add_days(date, step * DAYS_PER_WEEK),
        CalendarView::Day => add_days(date, step),
        CalendarView::Agenda => add_days(date, step * AGENDA_DAYS_TO_SHOW),
    }
}

fn week_start_of(date: Moment) -> Moment {
    let day = day_of(date);
    let week_start = day.start_of_week(WEEK_STARTS_ON);
    start_of(week_start)
}

fn week_end_of(date: Moment) -> Moment {
    let day = day_of(date);
    let week_end = day.end_of_week(WEEK_STARTS_ON);
    start_of(week_end)
}

pub fn period_key_of(date: Moment, view: CalendarView) -> String {
    match view {
        CalendarView::Year => year_text(date),
        CalendarView::Month => month_key_of(date),
        CalendarView::Week => day_key_of(week_start_of(date)),
        _ => day_key_of(date),
    }
}

pub fn period_unit_of(view: CalendarView) -> String {
    match view {
        CalendarView::Day => "day".to_string(),
        CalendarView::Week => "week".to_string(),
        CalendarView::Month => "month".to_string(),
        CalendarView::Year => "year".to_string(),
        CalendarView::Agenda => format!("{AGENDA_DAYS_TO_SHOW} days"),
    }
}

fn period_range_of(date: Moment, view: CalendarView) -> (Moment, Moment) {
    if view == CalendarView::Week {
        let start = week_start_of(date);
        let end = week_end_of(date);
        return (start, end);
    }
    let end = add_days(date, AGENDA_DAYS_TO_SHOW - 1);
    (date, end)
}

fn is_same_year(first: Moment, second: Moment) -> bool {
    day_of(first).year() == day_of(second).year()
}

fn is_same_month(first: Moment, second: Moment) -> bool {
    day_of(first).is_same_month(day_of(second))
}

fn full_range_title_of(start: Moment, end: Moment) -> String {
    if !is_same_year(start, end) {
        let start_label = month_day_year(start);
        let end_label = month_day_year(end);
        return format!("{start_label} – {end_label}");
    }
    if !is_same_month(start, end) {
        let start_label = month_day(start);
        let end_label = month_day_year(end);
        return format!("{start_label} – {end_label}");
    }
    let start_label = month_day(start);
    let end_label = day_year(end);
    format!("{start_label} – {end_label}")
}

fn short_range_title_of(start: Moment, end: Moment) -> String {
    let start_label = month_day(start);
    if !is_same_month(start, end) {
        let end_label = month_day(end);
        return format!("{start_label} – {end_label}");
    }
    let end_label = day_number(end);
    format!("{start_label} – {end_label}")
}

/// The heading of a period, in full and in a short form for narrow headers.
pub fn period_title_of(date: Moment, view: CalendarView) -> (String, String) {
    match view {
        CalendarView::Year => {
            let year = year_text(date);
            (year.clone(), year)
        }
        CalendarView::Month => (month_year(date), short_month_year(date)),
        CalendarView::Day => (full_date(date), short_weekday_month_day(date)),
        _ => {
            let (start, end) = period_range_of(date, view);
            let full = full_range_title_of(start, end);
            let short = short_range_title_of(start, end);
            (full, short)
        }
    }
}

fn relative_day_of(date: Moment) -> Option<String> {
    let days = days_from_today(date);
    match days {
        0 => Some("Today".to_string()),
        1 => Some("Tomorrow".to_string()),
        -1 => Some("Yesterday".to_string()),
        _ => None,
    }
}

/// A short hint beside the heading: the week number, or where the day sits from today.
pub fn period_caption_of(date: Moment, view: CalendarView) -> Option<String> {
    match view {
        CalendarView::Week => {
            let week_number = week_number_of(date);
            Some(format!("Week {week_number}"))
        }
        CalendarView::Day => relative_day_of(date),
        _ => None,
    }
}

/// The days of the week that holds `date`, from Sunday.
pub fn week_days_of(date: Moment) -> Vec<Moment> {
    let week_start = week_start_of(date);
    (0..DAYS_PER_WEEK)
        .map(|index| add_days(week_start, index))
        .collect()
}
