//! Days of the calendar, against what date-fns 4.4 gives for the same
//! dates: 17,631 cases drawn at random (years 10 to 9990) agreed when the
//! module was written; these keep the edges.

use ndekoui_core::date::{CalendarDate, days_in_month, is_leap_year, year_digits};

fn day(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::new(year, month, day).unwrap()
}

#[test]
fn refuses_days_a_month_does_not_have() {
    assert!(CalendarDate::new(2026, 2, 29).is_none());
    assert!(CalendarDate::new(2024, 2, 29).is_some());
    assert!(CalendarDate::new(2026, 13, 1).is_none());
    assert!(CalendarDate::new(2026, 0, 1).is_none());
    assert!(CalendarDate::new(2026, 4, 31).is_none());
    assert!(CalendarDate::new(2026, 4, 0).is_none());
}

#[test]
fn counts_leap_years_as_the_gregorian_calendar() {
    assert!(is_leap_year(2024));
    assert!(is_leap_year(2000));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2026));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(days_in_month(2026, 11), 30);
    assert_eq!(days_in_month(2026, 12), 31);
}

#[test]
fn numbers_weekdays_as_get_day() {
    assert_eq!(day(1970, 1, 1).weekday(), 4);
    assert_eq!(day(2026, 11, 20).weekday(), 5);
    assert_eq!(day(2026, 11, 1).weekday(), 0);
    assert_eq!(day(1969, 12, 31).weekday(), 3);
    assert_eq!(day(2000, 2, 29).weekday(), 2);
}

#[test]
fn counts_days_from_the_epoch_both_ways() {
    assert_eq!(day(1970, 1, 1).days_since_epoch(), 0);
    assert_eq!(day(1969, 12, 31).days_since_epoch(), -1);
    assert_eq!(day(2026, 11, 20).days_since_epoch(), 20_777);
    let far = CalendarDate::from_days_since_epoch(-719_468);
    assert_eq!(far, day(0, 3, 1));
    for days in [-800_000, -1, 0, 59, 60, 20_777, 2_932_896] {
        let date = CalendarDate::from_days_since_epoch(days);
        assert_eq!(date.days_since_epoch(), days);
    }
}

#[test]
fn adds_days_across_months_and_years() {
    assert_eq!(day(2026, 11, 30).add_days(1), day(2026, 12, 1));
    assert_eq!(day(2026, 12, 31).add_days(1), day(2027, 1, 1));
    assert_eq!(day(2024, 2, 28).add_days(1), day(2024, 2, 29));
    assert_eq!(day(2026, 3, 1).add_days(-1), day(2026, 2, 28));
    assert_eq!(day(2026, 11, 20).add_weeks(-3), day(2026, 10, 30));
}

#[test]
fn adds_months_keeping_the_day_or_the_months_last() {
    assert_eq!(day(2026, 1, 31).add_months(1), day(2026, 2, 28));
    assert_eq!(day(2024, 1, 31).add_months(1), day(2024, 2, 29));
    assert_eq!(day(2026, 3, 31).add_months(-1), day(2026, 2, 28));
    assert_eq!(day(2026, 11, 20).add_months(2), day(2027, 1, 20));
    assert_eq!(day(2026, 1, 15).add_months(-1), day(2025, 12, 15));
    assert_eq!(day(2026, 5, 31).add_months(-27), day(2024, 2, 29));
    assert_eq!(day(2024, 2, 29).add_years(1), day(2025, 2, 28));
    assert_eq!(day(2024, 2, 29).add_years(4), day(2028, 2, 29));
}

#[test]
fn finds_the_ends_of_months_and_weeks() {
    let friday = day(2026, 11, 20);
    assert_eq!(friday.start_of_month(), day(2026, 11, 1));
    assert_eq!(friday.end_of_month(), day(2026, 11, 30));
    assert_eq!(friday.start_of_year(), day(2026, 1, 1));
    assert_eq!(friday.start_of_week(0), day(2026, 11, 15));
    assert_eq!(friday.end_of_week(0), day(2026, 11, 21));
    assert_eq!(friday.start_of_week(1), day(2026, 11, 16));
    assert_eq!(friday.end_of_week(1), day(2026, 11, 22));
    let sunday = day(2026, 11, 1);
    assert_eq!(sunday.start_of_week(1), day(2026, 10, 26));
    assert_eq!(sunday.start_of_week(0), sunday);
    let saturday = day(2026, 11, 21);
    assert_eq!(saturday.start_of_week(6), saturday);
    assert_eq!(saturday.end_of_week(6), day(2026, 11, 27));
}

#[test]
fn measures_calendar_days_and_months() {
    assert_eq!(day(2026, 12, 1).days_since(day(2026, 11, 20)), 11);
    assert_eq!(day(2026, 11, 20).days_since(day(2026, 12, 1)), -11);
    assert_eq!(day(2027, 1, 1).months_since(day(2026, 11, 30)), 2);
    assert_eq!(day(2026, 11, 30).months_since(day(2026, 11, 1)), 0);
    assert_eq!(day(2025, 12, 31).months_since(day(2026, 1, 1)), -1);
    assert!(day(2026, 11, 1).is_same_month(day(2026, 11, 30)));
    assert!(!day(2026, 11, 1).is_same_month(day(2025, 11, 1)));
}

#[test]
fn writes_and_reads_iso_dates() {
    assert_eq!(day(2026, 11, 2).iso_string(), "2026-11-02");
    assert_eq!(day(2026, 12, 2).month_id(), "2026-12");
    assert_eq!(day(857, 6, 7).iso_string(), "0857-06-07");
    assert_eq!(year_digits(42), "0042");
    assert_eq!(
        CalendarDate::parse_iso("2026-11-20"),
        Some(day(2026, 11, 20))
    );
    assert_eq!(CalendarDate::parse_iso("2026-02-30"), None);
    assert_eq!(CalendarDate::parse_iso("2026-11"), None);
    assert_eq!(CalendarDate::parse_iso("2026-11-20-1"), None);
    assert_eq!(day(2026, 11, 20).to_string(), "2026-11-20");
}

#[test]
fn orders_days_as_the_calendar() {
    assert!(day(2026, 11, 20) < day(2026, 11, 21));
    assert!(day(2026, 11, 30) < day(2026, 12, 1));
    assert!(day(2025, 12, 31) < day(2026, 1, 1));
}
