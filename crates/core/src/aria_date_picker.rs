//! React Aria's `DatePicker` and `DateRangePicker` without the page: the
//! labels a picker writes, what a range's description says, and why a
//! range is invalid, in `en-US`.
//!
//! Ported from `react-stately` 3.51.0 (`useDateRangePickerState`,
//! `getRangeValidationResult`) and `react-aria` 3.53.1 (`useDatePicker`,
//! `useDateRangePicker`), Apache License 2.0, Copyright 2020 Adobe.
//! THIRD_PARTY_NOTICES.md holds the notice.

use crate::date::CalendarDate;
use crate::date_format::month_name;

/// The label of the button that opens the calendar.
pub const CALENDAR_LABEL: &str = "Calendar";

/// The label a range's start field adds to each of its segments.
pub const START_DATE_LABEL: &str = "Start Date";

/// The label a range's end field adds to each of its segments.
pub const END_DATE_LABEL: &str = "End Date";

/// The error of a day that cannot be chosen.
const UNAVAILABLE_DATE: &str = "Selected date unavailable.";

/// The error of a range that ends before it starts.
const RANGE_REVERSED: &str = "Start date must be before end date.";

/// A day as the description writes it: `November 20, 2026`.
fn long_date(date: CalendarDate) -> String {
    let month = month_name(date);
    let day = date.day();
    let year = date.year();
    format!("{month} {day}, {year}")
}

/// What a range picker's value says to screen readers:
/// `Selected Range: November 20, 2026 to November 24, 2026`.
pub fn range_description(start: CalendarDate, end: CalendarDate) -> String {
    let start = long_date(start);
    let end = long_date(end);
    format!("Selected Range: {start} to {end}")
}

/// Why the range from `start` to `end`, as typed, is invalid, each reason
/// once: a day that cannot be chosen at either end, or an end before the
/// start.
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
