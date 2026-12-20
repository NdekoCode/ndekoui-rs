//! Periods read from what a person types: `last 2 weeks`, `q3`,
//! `since sep 3`, `this month` or `sep`.

use ndekoui_dioxus::date::CalendarDate;

use super::typed_date::{
    LONGEST_REACH_DAYS, TypedDateOptions, TypedDateReading, days_per_unit_of, has_digits_only,
    month_number_of, read_typed_date, short_month_label_of,
};

/// Weeks start on Monday.
const MONDAY: u32 = 1;

/// The last day of a week, counted from its first.
const LAST_DAY_OF_WEEK: i64 = 6;

const MONTHS_PER_QUARTER: i32 = 3;

/// The last month of a quarter, counted from its first.
const LAST_MONTH_OF_QUARTER: i32 = 2;

/// December, counted from January.
const LAST_MONTH_OF_YEAR: i32 = 11;

/// JavaScript's `Date` reads a year under 100 as one from 1900 on.
const FIRST_FULL_YEAR: i32 = 100;

const TWENTIETH_CENTURY: i32 = 1900;

const COUNTED_LEADS: [&str; 2] = ["last", "past"];

const COUNTED_UNITS: [&str; 6] = ["day", "days", "week", "weeks", "month", "months"];

const QUARTER_DIGITS: [&str; 4] = ["1", "2", "3", "4"];

const YEAR_DIGITS: usize = 4;

const SINCE_LEAD: &str = "since ";

/// Days from `from` to `to`, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    pub from: CalendarDate,
    pub to: CalendarDate,
}

/// A period the panel offers as a row: what it reads and what it shows.
pub struct PeriodPreset {
    pub phrase: &'static str,
    pub label: &'static str,
}

pub const PERIOD_PRESETS: [PeriodPreset; 6] = [
    PeriodPreset {
        phrase: "last 7 days",
        label: "Last 7 days",
    },
    PeriodPreset {
        phrase: "last 30 days",
        label: "Last 30 days",
    },
    PeriodPreset {
        phrase: "this month",
        label: "This month",
    },
    PeriodPreset {
        phrase: "last month",
        label: "Last month",
    },
    PeriodPreset {
        phrase: "this quarter",
        label: "This quarter",
    },
    PeriodPreset {
        phrase: "year to date",
        label: "Year to date",
    },
];

/// Lower case, single spaces between words, none around them.
fn normalized(text: &str) -> String {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    words.join(" ")
}

fn last_days_of(today: CalendarDate, days: i64) -> Period {
    let reach = days - 1;
    let from = today.add_days(-reach);
    Period { from, to: today }
}

/// The first day of the quarter `date` falls in.
fn start_of_quarter(date: CalendarDate) -> CalendarDate {
    let month = date.month() as i32;
    let month_index = month - 1;
    let months_into_quarter = month_index % MONTHS_PER_QUARTER;
    let month_start = date.start_of_month();
    month_start.add_months(-months_into_quarter)
}

/// The last day of the quarter that starts on `quarter_start`.
fn end_of_quarter(quarter_start: CalendarDate) -> CalendarDate {
    let last_month = quarter_start.add_months(LAST_MONTH_OF_QUARTER);
    last_month.end_of_month()
}

/// `last 2 weeks`, `past 30 days`, as
/// `^(?:last|past) (\d+) (days?|weeks?|months?)$`: the amount and the unit.
fn counted_parts_of(text: &str) -> Option<(&str, &str)> {
    let words: Vec<&str> = text.split(' ').collect();
    let [lead, amount, unit] = words.as_slice() else {
        return None;
    };
    let is_lead = COUNTED_LEADS.contains(lead);
    let has_amount = !amount.is_empty();
    let is_all_digits = amount.chars().all(|character| character.is_ascii_digit());
    let is_unit = COUNTED_UNITS.contains(unit);
    let is_counted = is_lead && has_amount && is_all_digits && is_unit;
    if !is_counted {
        return None;
    }
    Some((*amount, *unit))
}

/// The days up to today: `last 2 weeks` is the 14 days ending today, `last
/// 3 months` starts the day after the same day three months ago.
fn counted_period_of(amount_text: &str, unit: &str, today: CalendarDate) -> Option<Period> {
    let amount: i64 = amount_text.parse().ok()?;
    if amount < 1 {
        return None;
    }
    let days_per_unit = days_per_unit_of(unit);
    let reach = amount.checked_mul(days_per_unit)?;
    if reach > LONGEST_REACH_DAYS {
        return None;
    }
    if !unit.starts_with('m') {
        return Some(last_days_of(today, reach));
    }
    let months = amount as i32;
    let months_ago = today.add_months(-months);
    let from = months_ago.add_days(1);
    Some(Period { from, to: today })
}

/// The year JavaScript's `Date` makes of `year`: one under 100 reads as
/// one from 1900 on.
fn date_year_of(year: i32) -> i32 {
    let is_short = (0..FIRST_FULL_YEAR).contains(&year);
    if is_short {
        return TWENTIETH_CENTURY + year;
    }
    year
}

/// `q3` or `q3 2025`, as `^q([1-4])(?: (\d{4}))?$`: the quarter and the
/// year as typed.
fn quarter_parts_of(text: &str) -> Option<(&str, Option<&str>)> {
    let words: Vec<&str> = text.split(' ').collect();
    let (quarter_word, year) = match words.as_slice() {
        [quarter_word] => (*quarter_word, None),
        [quarter_word, year] => (*quarter_word, Some(*year)),
        _ => return None,
    };
    let digit = quarter_word.strip_prefix('q')?;
    let is_quarter = QUARTER_DIGITS.contains(&digit);
    let is_year = year.is_none_or(|year| has_digits_only(year, YEAR_DIGITS));
    let is_quarter_period = is_quarter && is_year;
    if !is_quarter_period {
        return None;
    }
    Some((digit, year))
}

fn quarter_year_of(raw_year: Option<&str>, today: CalendarDate) -> Option<i32> {
    let Some(raw_year) = raw_year else {
        return Some(today.year());
    };
    let year: i32 = raw_year.parse().ok()?;
    Some(date_year_of(year))
}

/// A quarter up to today at most; none when it has not started.
fn quarter_period_of(digit: &str, raw_year: Option<&str>, today: CalendarDate) -> Option<Period> {
    let quarter: i32 = digit.parse().ok()?;
    let year = quarter_year_of(raw_year, today)?;
    let quarter_index = quarter - 1;
    let months_before = quarter_index * MONTHS_PER_QUARTER;
    let year_start = CalendarDate::new(year, 1, 1)?;
    let from = year_start.add_months(months_before);
    if from > today {
        return None;
    }
    let quarter_end = end_of_quarter(from);
    let to = quarter_end.min(today);
    Some(Period { from, to })
}

/// What follows `since `, as `^since (.+)$`.
fn since_rest_of(text: &str) -> Option<&str> {
    let rest = text.strip_prefix(SINCE_LEAD)?;
    if rest.is_empty() {
        return None;
    }
    Some(rest)
}

/// From the day typed after `since` to today; a day with no year is its
/// latest one.
fn since_period_of(rest: &str, today: CalendarDate) -> Option<Period> {
    let options = TypedDateOptions {
        today,
        with_time: false,
        is_day_first: false,
        looks_back: true,
    };
    let reading = read_typed_date(rest, options);
    let TypedDateReading::Ready(typed) = reading else {
        return None;
    };
    let from = typed.date;
    if from > today {
        return None;
    }
    Some(Period { from, to: today })
}

/// A month named on its own is its latest one: "sep" in November is this
/// September, "dec" is last December.
fn month_period_of(text: &str, today: CalendarDate) -> Option<Period> {
    let month = month_number_of(text)?;
    let is_later = month > today.month();
    let mut year = today.year();
    if is_later {
        year -= 1;
    }
    let from = CalendarDate::new(year, month, 1)?;
    let month_end = from.end_of_month();
    let to = month_end.min(today);
    Some(Period { from, to })
}

fn yesterday_of(today: CalendarDate) -> Period {
    let yesterday = today.add_days(-1);
    Period {
        from: yesterday,
        to: yesterday,
    }
}

fn last_week_of(week_start: CalendarDate) -> Period {
    let from = week_start.add_weeks(-1);
    let to = from.add_days(LAST_DAY_OF_WEEK);
    Period { from, to }
}

fn last_month_of(today: CalendarDate) -> Period {
    let last_month = today.add_months(-1);
    let from = last_month.start_of_month();
    let to = last_month.end_of_month();
    Period { from, to }
}

fn last_quarter_of(quarter_start: CalendarDate) -> Period {
    let from = quarter_start.add_months(-MONTHS_PER_QUARTER);
    let to = end_of_quarter(from);
    Period { from, to }
}

fn last_year_of(today: CalendarDate) -> Period {
    let last_year = today.add_years(-1);
    let from = last_year.start_of_year();
    let december = from.add_months(LAST_MONTH_OF_YEAR);
    let to = december.end_of_month();
    Period { from, to }
}

fn named_period_of(text: &str, today: CalendarDate) -> Option<Period> {
    let week_start = today.start_of_week(MONDAY);
    let month_start = today.start_of_month();
    let quarter_start = start_of_quarter(today);
    let year_start = today.start_of_year();
    let period = match text {
        "today" => Period {
            from: today,
            to: today,
        },
        "yesterday" => yesterday_of(today),
        "this week" => Period {
            from: week_start,
            to: today,
        },
        "last week" => last_week_of(week_start),
        "this month" => Period {
            from: month_start,
            to: today,
        },
        "last month" => last_month_of(today),
        "this quarter" => Period {
            from: quarter_start,
            to: today,
        },
        "last quarter" => last_quarter_of(quarter_start),
        "this year" | "year to date" | "ytd" => Period {
            from: year_start,
            to: today,
        },
        "last year" => last_year_of(today),
        _ => return None,
    };
    Some(period)
}

/// Reads `text` as a period up to `today`: none when it reads as nothing.
pub fn read_period(text: &str, today: CalendarDate) -> Option<Period> {
    let clean = normalized(text);
    if clean.is_empty() {
        return None;
    }
    let named = named_period_of(&clean, today);
    if named.is_some() {
        return named;
    }
    if let Some((amount, unit)) = counted_parts_of(&clean) {
        return counted_period_of(amount, unit, today);
    }
    if let Some((digit, raw_year)) = quarter_parts_of(&clean) {
        return quarter_period_of(digit, raw_year, today);
    }
    if let Some(rest) = since_rest_of(&clean) {
        return since_period_of(rest, today);
    }
    month_period_of(&clean, today)
}

/// The period of the same length that ends the day before `period` starts.
pub fn previous_period_of(period: Period) -> Period {
    let span = period.to.days_since(period.from);
    let to = period.from.add_days(-1);
    let from = to.add_days(-span);
    Period { from, to }
}

/// `MMM d, y` with the year, `MMM d` without: `Sep 3, 2025`.
fn day_text_of(date: CalendarDate, has_year: bool) -> String {
    let month = short_month_label_of(date);
    let day = date.day();
    if !has_year {
        return format!("{month} {day}");
    }
    let year = date.year();
    format!("{month} {day}, {year}")
}

/// `Sep 3 to Nov 20`, with the years when either end is not this year;
/// one day alone when the period is one day.
pub fn period_text_of(period: Period, today: CalendarDate) -> String {
    let this_year = today.year();
    let is_from_this_year = period.from.year() == this_year;
    let is_to_this_year = period.to.year() == this_year;
    let has_year = !is_from_this_year || !is_to_this_year;
    let from = day_text_of(period.from, has_year);
    let is_one_day = period.from == period.to;
    if is_one_day {
        return from;
    }
    let to = day_text_of(period.to, has_year);
    format!("{from} to {to}")
}
