//! Days of the calendar, as the date items count them: a year, a month and
//! a day of the proleptic Gregorian calendar, with no time and no time zone.
//! The arithmetic follows date-fns, which react-day-picker uses, and
//! `@internationalized/date`, which React Aria uses: adding months keeps the
//! day unless the month is shorter, then takes its last day.
//!
//! ```
//! use ndekoui_core::date::CalendarDate;
//!
//! let day = CalendarDate::new(2026, 1, 31).unwrap();
//! let next_month = day.add_months(1);
//! assert_eq!(next_month.iso_string(), "2026-02-28");
//! ```

use std::fmt;

/// Days from the start of the proleptic Gregorian calendar's 400-year cycle
/// in which 1970-01-01 falls, to that day.
const UNIX_EPOCH_SHIFT: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;
/// The last day of a 400-year cycle, counted from 0.
const LAST_DAY_OF_ERA: i64 = 146_096;
/// The last day of a four-year span, counted from 0.
const LAST_DAY_OF_FOUR_YEARS: i64 = 1_460;
/// The last day of a century without its leap day, counted from 0.
const LAST_DAY_OF_CENTURY: i64 = 36_524;
const DAYS_PER_YEAR: i64 = 365;
const YEARS_PER_ERA: i64 = 400;
const DAYS_PER_WEEK: i64 = 7;
const MONTHS_PER_YEAR: i32 = 12;
/// 1970-01-01 was a Thursday.
const EPOCH_WEEKDAY: i64 = 4;
const FIRST_MONTH: u32 = 1;
const LAST_MONTH: u32 = 12;
const FIRST_DAY: u32 = 1;
const FEBRUARY: u32 = 2;
const DAYS_IN_LEAP_FEBRUARY: u32 = 29;
const DAYS_IN_FEBRUARY: u32 = 28;
const SHORT_MONTH_DAYS: u32 = 30;
const LONG_MONTH_DAYS: u32 = 31;

/// A day of the calendar: a year, a month from 1 to 12 and a day of that
/// month. Dates compare in the order of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    year: i32,
    month: u32,
    day: u32,
}

/// A day of the week, as JavaScript's `getDay` numbers it: 0 for Sunday, 1
/// for Monday, up to 6 for Saturday.
pub type WeekdayIndex = u32;

/// Whether `year` has a 29 February.
pub fn is_leap_year(year: i32) -> bool {
    let is_fourth = year % 4 == 0;
    let is_hundredth = year % 100 == 0;
    let is_four_hundredth = year % 400 == 0;
    let is_plain_leap = is_fourth && !is_hundredth;
    is_plain_leap || is_four_hundredth
}

/// How many days `month` of `year` has.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let is_february = month == FEBRUARY;
    if is_february {
        return february_days(year);
    }
    let is_short = matches!(month, 4 | 6 | 9 | 11);
    if is_short {
        return SHORT_MONTH_DAYS;
    }
    LONG_MONTH_DAYS
}

fn february_days(year: i32) -> u32 {
    let is_leap = is_leap_year(year);
    if is_leap {
        return DAYS_IN_LEAP_FEBRUARY;
    }
    DAYS_IN_FEBRUARY
}

/// The month counted from March, so February ends the year and its leap
/// day falls last.
fn month_from_march(month: u32) -> i64 {
    let month = i64::from(month);
    let shifted = month + 9;
    shifted % 12
}

/// Days in the months before `march_month` of a year counted from March.
fn days_before_march_month(march_month: i64) -> i64 {
    let scaled = 153 * march_month;
    let rounded = scaled + 2;
    rounded / 5
}

/// Leap days in the first `year_of_era` years of a 400-year cycle.
fn leap_days_in(year_of_era: i64) -> i64 {
    let fourth_years = year_of_era / 4;
    let hundredth_years = year_of_era / 100;
    fourth_years - hundredth_years
}

/// Days from 1970-01-01 to the day, the inverse of `civil_from_days`.
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let starts_in_january_or_february = month <= FEBRUARY;
    let mut year = i64::from(year);
    if starts_in_january_or_february {
        year -= 1;
    }
    let era = year.div_euclid(YEARS_PER_ERA);
    let year_of_era = year.rem_euclid(YEARS_PER_ERA);
    let march_month = month_from_march(month);
    let days_before_month = days_before_march_month(march_month);
    let day_number = i64::from(day);
    let day_index = day_number - 1;
    let day_of_year = days_before_month + day_index;
    let leap_days = leap_days_in(year_of_era);
    let plain_days = year_of_era * DAYS_PER_YEAR;
    let day_of_era = plain_days + leap_days + day_of_year;
    let days_before_era = era * DAYS_PER_ERA;
    let days_since_cycle_start = days_before_era + day_of_era;
    days_since_cycle_start - UNIX_EPOCH_SHIFT
}

/// The year of its 400-year cycle that `day_of_era` falls in.
fn year_of_era_of(day_of_era: i64) -> i64 {
    let four_year_leap_days = day_of_era / LAST_DAY_OF_FOUR_YEARS;
    let century_leap_days = day_of_era / LAST_DAY_OF_CENTURY;
    let era_leap_days = day_of_era / LAST_DAY_OF_ERA;
    let without_centuries = four_year_leap_days - century_leap_days;
    let leap_days = without_centuries + era_leap_days;
    let without_leap_days = day_of_era - leap_days;
    without_leap_days / DAYS_PER_YEAR
}

/// The day `days` days after 1970-01-01.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let shifted = days + UNIX_EPOCH_SHIFT;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
    let year_of_era = year_of_era_of(day_of_era);
    let leap_days = leap_days_in(year_of_era);
    let plain_days = DAYS_PER_YEAR * year_of_era;
    let days_before_year = plain_days + leap_days;
    let day_of_year = day_of_era - days_before_year;
    let scaled_day = 5 * day_of_year;
    let rounded_day = scaled_day + 2;
    let march_month = rounded_day / 153;
    let days_before_month = days_before_march_month(march_month);
    let day_index = day_of_year - days_before_month;
    let day = day_index + 1;
    let is_before_march = march_month >= 10;
    let mut month = march_month + 3;
    if is_before_march {
        month = march_month - 9;
    }
    let era_years = era * YEARS_PER_ERA;
    let mut year = year_of_era + era_years;
    if is_before_march {
        year += 1;
    }
    (year as i32, month as u32, day as u32)
}

impl CalendarDate {
    /// The day, when `month` is between 1 and 12 and `day` is a day of that
    /// month.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let is_month = (FIRST_MONTH..=LAST_MONTH).contains(&month);
        if !is_month {
            return None;
        }
        let last_day = days_in_month(year, month);
        let is_day = (FIRST_DAY..=last_day).contains(&day);
        if !is_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// The day `days` days after 1970-01-01, or before it when negative.
    pub fn from_days_since_epoch(days: i64) -> Self {
        let (year, month, day) = civil_from_days(days);
        Self { year, month, day }
    }

    /// Reads `yyyy-MM-dd`, the form `iso_string` writes.
    pub fn parse_iso(text: &str) -> Option<Self> {
        let mut pieces = text.split('-');
        let year_text = pieces.next()?;
        let month_text = pieces.next()?;
        let day_text = pieces.next()?;
        let has_more = pieces.next().is_some();
        if has_more {
            return None;
        }
        let year = year_text.parse().ok()?;
        let month = month_text.parse().ok()?;
        let day = day_text.parse().ok()?;
        Self::new(year, month, day)
    }

    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, from 1 for January to 12 for December.
    pub fn month(self) -> u32 {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u32 {
        self.day
    }

    /// Days from 1970-01-01 to this day, negative before it.
    pub fn days_since_epoch(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// The day of the week, as JavaScript's `getDay` numbers it.
    pub fn weekday(self) -> WeekdayIndex {
        let days = self.days_since_epoch();
        let shifted = days + EPOCH_WEEKDAY;
        let index = shifted.rem_euclid(DAYS_PER_WEEK);
        index as WeekdayIndex
    }

    /// The day `days` days later, or earlier when negative.
    pub fn add_days(self, days: i64) -> Self {
        let start = self.days_since_epoch();
        let moved = start + days;
        Self::from_days_since_epoch(moved)
    }

    /// The day `weeks` weeks later, or earlier when negative.
    pub fn add_weeks(self, weeks: i64) -> Self {
        let days = weeks * DAYS_PER_WEEK;
        self.add_days(days)
    }

    /// The same day `months` months later, or earlier when negative. A day
    /// the target month does not have becomes its last day, as date-fns'
    /// `addMonths` and `@internationalized/date` constrain it.
    pub fn add_months(self, months: i32) -> Self {
        let month_number = self.month as i32;
        let month_index = month_number - 1;
        let moved_index = month_index + months;
        let year_shift = moved_index.div_euclid(MONTHS_PER_YEAR);
        let target_index = moved_index.rem_euclid(MONTHS_PER_YEAR);
        let target_year = self.year + year_shift;
        let target_month_index = target_index as u32;
        let target_month = target_month_index + 1;
        let last_day = days_in_month(target_year, target_month);
        let target_day = self.day.min(last_day);
        Self {
            year: target_year,
            month: target_month,
            day: target_day,
        }
    }

    /// The same day `years` years later, or earlier when negative: 29
    /// February becomes 28 February in a year without it.
    pub fn add_years(self, years: i32) -> Self {
        let months = years * MONTHS_PER_YEAR;
        self.add_months(months)
    }

    /// The first day of the month.
    pub fn start_of_month(self) -> Self {
        Self {
            day: FIRST_DAY,
            ..self
        }
    }

    /// The last day of the month.
    pub fn end_of_month(self) -> Self {
        let last_day = days_in_month(self.year, self.month);
        Self {
            day: last_day,
            ..self
        }
    }

    /// The first day of the year.
    pub fn start_of_year(self) -> Self {
        Self {
            month: FIRST_MONTH,
            day: FIRST_DAY,
            ..self
        }
    }

    /// The first day of the week this day falls in, for weeks that start on
    /// `week_starts_on`, as date-fns' `startOfWeek` finds it.
    pub fn start_of_week(self, week_starts_on: WeekdayIndex) -> Self {
        let weekday = i64::from(self.weekday());
        let start = i64::from(week_starts_on);
        let offset = weekday - start;
        let days_into_week = offset.rem_euclid(DAYS_PER_WEEK);
        self.add_days(-days_into_week)
    }

    /// The last day of the week this day falls in, for weeks that start on
    /// `week_starts_on`, as date-fns' `endOfWeek` finds it.
    pub fn end_of_week(self, week_starts_on: WeekdayIndex) -> Self {
        let start = self.start_of_week(week_starts_on);
        let last_offset = DAYS_PER_WEEK - 1;
        start.add_days(last_offset)
    }

    /// How many days lie from `other` to this day: positive when this day
    /// comes later, as date-fns' `differenceInCalendarDays(this, other)`.
    pub fn days_since(self, other: Self) -> i64 {
        let this_days = self.days_since_epoch();
        let other_days = other.days_since_epoch();
        this_days - other_days
    }

    /// How many months lie from `other`'s month to this day's: positive
    /// when this month comes later, as date-fns'
    /// `differenceInCalendarMonths(this, other)`.
    pub fn months_since(self, other: Self) -> i32 {
        let year_difference = self.year - other.year;
        let this_month = self.month as i32;
        let other_month = other.month as i32;
        let month_difference = this_month - other_month;
        let year_months = year_difference * MONTHS_PER_YEAR;
        year_months + month_difference
    }

    /// Whether both days fall in the same month of the same year.
    pub fn is_same_month(self, other: Self) -> bool {
        let is_same_year = self.year == other.year;
        let is_same_month = self.month == other.month;
        is_same_year && is_same_month
    }

    /// The day as `yyyy-MM-dd`, such as `2026-11-20`.
    pub fn iso_string(self) -> String {
        let year = year_digits(self.year);
        format!("{year}-{:02}-{:02}", self.month, self.day)
    }

    /// The month as `yyyy-MM`, such as `2026-11`.
    pub fn month_id(self) -> String {
        let year = year_digits(self.year);
        format!("{year}-{:02}", self.month)
    }
}

/// The year in at least four digits, as date-fns' `yyyy` writes it.
pub fn year_digits(year: i32) -> String {
    let is_negative = year < 0;
    if is_negative {
        let magnitude = year.unsigned_abs();
        return format!("-{magnitude:04}");
    }
    format!("{year:04}")
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.iso_string();
        formatter.write_str(&text)
    }
}
