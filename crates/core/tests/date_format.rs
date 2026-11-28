//! Each expected text is what Node 24's `Intl.DateTimeFormat('en-US')`
//! writes for the same options.

use ndekoui_core::date::CalendarDate;
use ndekoui_core::date_format::{
    full_date, full_date_range, month_and_year, month_name, narrow_weekday_name, weekday_name,
};

fn date(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("a valid date")
}

#[test]
fn writes_full_dates() {
    let cases = [
        (date(2026, 11, 1), "Sunday, November 1, 2026"),
        (date(2026, 11, 20), "Friday, November 20, 2026"),
        (date(2024, 2, 29), "Thursday, February 29, 2024"),
        (date(2027, 1, 4), "Monday, January 4, 2027"),
        (date(1999, 12, 31), "Friday, December 31, 1999"),
        (date(999, 6, 15), "Saturday, June 15, 999"),
        (date(10000, 1, 1), "Saturday, January 1, 10000"),
        (date(1, 1, 1), "Monday, January 1, 1"),
    ];
    for (day, expected) in cases {
        assert_eq!(full_date(day), expected);
    }
}

#[test]
fn writes_months_and_years() {
    let cases = [
        (date(2026, 11, 1), "November 2026"),
        (date(2024, 2, 29), "February 2024"),
        (date(999, 6, 15), "June 999"),
        (date(10000, 1, 1), "January 10000"),
    ];
    for (day, expected) in cases {
        assert_eq!(month_and_year(day), expected);
    }
}

#[test]
fn names_months_and_weekdays() {
    assert_eq!(month_name(date(2026, 1, 1)), "January");
    assert_eq!(month_name(date(2026, 12, 1)), "December");
    let names: Vec<&str> = (0..7).map(weekday_name).collect();
    assert_eq!(
        names,
        [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday"
        ]
    );
    let narrow: Vec<&str> = (0..7).map(narrow_weekday_name).collect();
    assert_eq!(narrow, ["S", "M", "T", "W", "T", "F", "S"]);
}

#[test]
fn cuts_ranges_as_react_aria_does() {
    let cases = [
        (
            date(2026, 11, 20),
            date(2026, 11, 24),
            "Friday, November 20",
            "Tuesday, November 24, 2026",
        ),
        (
            date(2026, 11, 27),
            date(2026, 12, 1),
            "Friday, November 27",
            "Tuesday, December 1, 2026",
        ),
        (
            date(2026, 12, 25),
            date(2027, 1, 4),
            "Friday, December 25, 2026",
            "Monday, January 4, 2027",
        ),
        (
            date(2024, 2, 28),
            date(2024, 3, 1),
            "Wednesday, February 28",
            "Friday, March 1, 2024",
        ),
        (
            date(2026, 1, 1),
            date(2026, 12, 31),
            "Thursday, January 1",
            "Thursday, December 31, 2026",
        ),
        (
            date(1999, 12, 31),
            date(2000, 1, 1),
            "Friday, December 31, 1999",
            "Saturday, January 1, 2000",
        ),
    ];
    for (start, end, expected_start, expected_end) in cases {
        let (start_text, end_text) = full_date_range(start, end);
        assert_eq!(start_text, expected_start);
        assert_eq!(end_text, expected_end);
    }
}
