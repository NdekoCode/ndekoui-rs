use crate::date::CalendarDate;
use crate::date_format::month_name;

pub const CALENDAR_LABEL: &str = "Calendar";

pub const START_DATE_LABEL: &str = "Start Date";

pub const END_DATE_LABEL: &str = "End Date";

const UNAVAILABLE_DATE: &str = "Selected date unavailable.";

const RANGE_REVERSED: &str = "Start date must be before end date.";

fn long_date(date: CalendarDate) -> String {
    let month = month_name(date);
    let day = date.day();
    let year = date.year();
    format!("{month} {day}, {year}")
}

pub fn range_description(start: CalendarDate, end: CalendarDate) -> String {
    let start = long_date(start);
    let end = long_date(end);
    format!("Selected Range: {start} to {end}")
}

pub fn range_errors(
    start: CalendarDate,
    end: CalendarDate,
    start_unavailable: bool,
    end_unavailable: bool,
) -> Vec<String> {
    let mut errors = Vec::new();
    let has_unavailable = start_unavailable || end_unavailable;
    if has_unavailable {
        errors.push(UNAVAILABLE_DATE.to_string());
    }
    let is_reversed = end < start;
    if is_reversed {
        errors.push(RANGE_REVERSED.to_string());
    }
    errors
}
