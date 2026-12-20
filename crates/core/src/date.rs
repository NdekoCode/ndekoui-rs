use std::fmt;

const UNIX_EPOCH_SHIFT: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;
const LAST_DAY_OF_ERA: i64 = 146_096;
const LAST_DAY_OF_FOUR_YEARS: i64 = 1_460;
const LAST_DAY_OF_CENTURY: i64 = 36_524;
const DAYS_PER_YEAR: i64 = 365;
const YEARS_PER_ERA: i64 = 400;
const DAYS_PER_WEEK: i64 = 7;
const MONTHS_PER_YEAR: i32 = 12;
const EPOCH_WEEKDAY: i64 = 4;
const FIRST_MONTH: u32 = 1;
const LAST_MONTH: u32 = 12;
const FIRST_DAY: u32 = 1;
const FEBRUARY: u32 = 2;
const DAYS_IN_LEAP_FEBRUARY: u32 = 29;
const DAYS_IN_FEBRUARY: u32 = 28;
const SHORT_MONTH_DAYS: u32 = 30;
const LONG_MONTH_DAYS: u32 = 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    year: i32,
    month: u32,
    day: u32,
}

pub type WeekdayIndex = u32;

pub fn is_leap_year(year: i32) -> bool {
    let is_fourth = year % 4 == 0;
    let is_hundredth = year % 100 == 0;
    let is_four_hundredth = year % 400 == 0;
    let is_plain_leap = is_fourth && !is_hundredth;
    is_plain_leap || is_four_hundredth
}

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

fn month_from_march(month: u32) -> i64 {
    let month = i64::from(month);
    let shifted = month + 9;
    shifted % 12
}

fn days_before_march_month(march_month: i64) -> i64 {
    let scaled = 153 * march_month;
    let rounded = scaled + 2;
    rounded / 5
}

fn leap_days_in(year_of_era: i64) -> i64 {
    let fourth_years = year_of_era / 4;
    let hundredth_years = year_of_era / 100;
    fourth_years - hundredth_years
}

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

fn year_of_era_of(day_of_era: i64) -> i64 {
    let four_year_leap_days = day_of_era / LAST_DAY_OF_FOUR_YEARS;
    let century_leap_days = day_of_era / LAST_DAY_OF_CENTURY;
    let era_leap_days = day_of_era / LAST_DAY_OF_ERA;
    let without_centuries = four_year_leap_days - century_leap_days;
    let leap_days = without_centuries + era_leap_days;
    let without_leap_days = day_of_era - leap_days;
    without_leap_days / DAYS_PER_YEAR
}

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

    pub fn from_days_since_epoch(days: i64) -> Self {
        let (year, month, day) = civil_from_days(days);
        Self { year, month, day }
    }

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

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    pub fn days_since_epoch(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    pub fn weekday(self) -> WeekdayIndex {
        let days = self.days_since_epoch();
        let shifted = days + EPOCH_WEEKDAY;
        let index = shifted.rem_euclid(DAYS_PER_WEEK);
        index as WeekdayIndex
    }

    pub fn add_days(self, days: i64) -> Self {
        let start = self.days_since_epoch();
        let moved = start + days;
        Self::from_days_since_epoch(moved)
    }

    pub fn add_weeks(self, weeks: i64) -> Self {
        let days = weeks * DAYS_PER_WEEK;
        self.add_days(days)
    }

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

    pub fn add_years(self, years: i32) -> Self {
        let months = years * MONTHS_PER_YEAR;
        self.add_months(months)
    }

    pub fn start_of_month(self) -> Self {
        Self {
            day: FIRST_DAY,
            ..self
        }
    }

    pub fn end_of_month(self) -> Self {
        let last_day = days_in_month(self.year, self.month);
        Self {
            day: last_day,
            ..self
        }
    }

    pub fn start_of_year(self) -> Self {
        Self {
            month: FIRST_MONTH,
            day: FIRST_DAY,
            ..self
        }
    }

    pub fn start_of_week(self, week_starts_on: WeekdayIndex) -> Self {
        let weekday = i64::from(self.weekday());
        let start = i64::from(week_starts_on);
        let offset = weekday - start;
        let days_into_week = offset.rem_euclid(DAYS_PER_WEEK);
        self.add_days(-days_into_week)
    }

    pub fn end_of_week(self, week_starts_on: WeekdayIndex) -> Self {
        let start = self.start_of_week(week_starts_on);
        let last_offset = DAYS_PER_WEEK - 1;
        start.add_days(last_offset)
    }

    pub fn days_since(self, other: Self) -> i64 {
        let this_days = self.days_since_epoch();
        let other_days = other.days_since_epoch();
        this_days - other_days
    }

    pub fn months_since(self, other: Self) -> i32 {
        let year_difference = self.year - other.year;
        let this_month = self.month as i32;
        let other_month = other.month as i32;
        let month_difference = this_month - other_month;
        let year_months = year_difference * MONTHS_PER_YEAR;
        year_months + month_difference
    }

    pub fn is_same_month(self, other: Self) -> bool {
        let is_same_year = self.year == other.year;
        let is_same_month = self.month == other.month;
        is_same_year && is_same_month
    }

    pub fn iso_string(self) -> String {
        let year = year_digits(self.year);
        format!("{year}-{:02}-{:02}", self.month, self.day)
    }

    pub fn month_id(self) -> String {
        let year = year_digits(self.year);
        format!("{year}-{:02}", self.month)
    }
}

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
