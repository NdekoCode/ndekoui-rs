//! Dates read from what a person types: `next fri 3pm`, `in 3 days`,
//! `14 nov`, `2026-11-14` or `14/11`.

use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::label_weekday;

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

const WEEKDAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];

const MONTH_LABELS: [&str; 12] = [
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

const SHORT_MONTH_LABELS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const WEEKDAY_LEADS: [&str; 4] = ["", "this", "next", "on"];

const RELATIVE_UNITS: [&str; 11] = [
    "day", "days", "d", "week", "weeks", "w", "month", "months", "year", "years", "y",
];

const ORDINAL_SUFFIXES: [&str; 4] = ["st", "nd", "rd", "th"];

const NUMERIC_SEPARATORS: [char; 3] = ['.', '/', '-'];

/// A month or weekday name reads from its first three letters on.
const SHORTEST_NAME: usize = 3;

const DAYS_PER_WEEK: u32 = 7;

const HOURS_PER_HALF_DAY: u32 = 12;

const LAST_HOUR: u32 = 23;

const LAST_MINUTE: u32 = 59;

const NOON: Clock = Clock {
    hours: 12,
    minutes: 0,
};

/// A two digit year is one of this century.
const CENTURY: i32 = 2000;

/// JavaScript's `Date` reads a year under 100 as 1900 on, so such a date
/// never matches what was typed.
const FIRST_FULL_YEAR: i32 = 100;

/// The days JavaScript's `Date` reaches from today; a reach beyond it reads
/// as nothing.
pub const LONGEST_REACH_DAYS: i64 = 100_000_000;

const DAYS_PER_UNIT_DAY: i64 = 1;

const DAYS_PER_UNIT_WEEK: i64 = 7;

const DAYS_PER_UNIT_MONTH: i64 = 31;

const DAYS_PER_UNIT_YEAR: i64 = 366;

/// A time of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub hours: u32,
    pub minutes: u32,
}

/// A day read from the text, with its time when one was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypedDate {
    pub date: CalendarDate,
    pub clock: Option<Clock>,
}

/// What reading the text needs.
#[derive(Clone, Copy)]
pub struct TypedDateOptions {
    pub today: CalendarDate,
    pub with_time: bool,
    /// Which of day and month comes first in numbers such as 14/11.
    pub is_day_first: bool,
    /// Whether a date with no year lands the last time it came round
    /// rather than the next time it comes round, as React's
    /// `direction: 'past'`.
    pub looks_back: bool,
}

/// What the text reads as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedDateReading {
    Empty,
    Unreadable,
    Ready(TypedDate),
}

/// Where a match starts and ends in the text, in characters.
#[derive(Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
}

/// A time the text holds, and the clock it reads as: none for a time that
/// cannot be, such as `13pm`.
struct FoundTime {
    span: Span,
    clock: Option<Clock>,
}

/// The text without its time, the time, and whether the time is broken.
struct TimeSplit {
    rest: String,
    clock: Option<Clock>,
    is_broken: bool,
}

/// A day and a month (1 for January), in no order yet.
struct DayAndMonth {
    day: u32,
    month: u32,
}

/// Single spaces between words, none around them.
fn collapsed(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

fn is_digit_at(characters: &[char], index: usize) -> bool {
    let Some(character) = characters.get(index) else {
        return false;
    };
    character.is_ascii_digit()
}

fn is_word_character(character: char) -> bool {
    let is_letter_or_digit = character.is_ascii_alphanumeric();
    let is_underscore = character == '_';
    is_letter_or_digit || is_underscore
}

/// Whether a word starts at `index`, as `\b` before a word character.
fn starts_word(characters: &[char], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    let before = characters[index - 1];
    !is_word_character(before)
}

/// Whether a word ends right before `index`, as `\b` after a word
/// character.
fn ends_word(characters: &[char], index: usize) -> bool {
    let Some(after) = characters.get(index) else {
        return true;
    };
    !is_word_character(*after)
}

fn has_text_at(characters: &[char], index: usize, text: &str) -> bool {
    let wanted: Vec<char> = text.chars().collect();
    let end = index + wanted.len();
    let Some(found) = characters.get(index..end) else {
        return false;
    };
    found == wanted.as_slice()
}

fn after_spaces(characters: &[char], index: usize) -> usize {
    let mut next = index;
    while next < characters.len() {
        let is_space = characters[next].is_whitespace();
        if !is_space {
            break;
        }
        next += 1;
    }
    next
}

/// Past an `at ` that leads a time, as `(?:at\s+)?`.
fn after_at(characters: &[char], index: usize) -> usize {
    let has_at = has_text_at(characters, index, "at");
    if !has_at {
        return index;
    }
    let after_word = index + 2;
    let next = after_spaces(characters, after_word);
    let has_space = next > after_word;
    if !has_space {
        return index;
    }
    next
}

/// Up to `most` digits from `index`, and where they stop.
fn digits_at(characters: &[char], index: usize, most: usize) -> (String, usize) {
    let mut digits = String::new();
    let mut next = index;
    while digits.len() < most {
        let is_digit = is_digit_at(characters, next);
        if !is_digit {
            break;
        }
        digits.push(characters[next]);
        next += 1;
    }
    (digits, next)
}

/// `:30` after an hour, and where it stops.
fn minutes_at(characters: &[char], index: usize) -> (Option<String>, usize) {
    let has_colon = characters.get(index) == Some(&':');
    if !has_colon {
        return (None, index);
    }
    let minutes_start = index + 1;
    let (minutes, next) = digits_at(characters, minutes_start, 2);
    let has_two_digits = minutes.len() == 2;
    if !has_two_digits {
        return (None, index);
    }
    (Some(minutes), next)
}

/// Whether `am` or `pm` stands at `index`: true for `pm`.
fn meridiem_at(characters: &[char], index: usize) -> Option<bool> {
    let is_am = has_text_at(characters, index, "am");
    if is_am {
        return Some(false);
    }
    let is_pm = has_text_at(characters, index, "pm");
    if is_pm {
        return Some(true);
    }
    None
}

fn number_of(digits: &str) -> u32 {
    digits.parse().unwrap_or_default()
}

fn meridiem_clock_of(hour_text: &str, minutes_text: Option<&str>, is_pm: bool) -> Option<Clock> {
    let hour = number_of(hour_text);
    let minutes_digits = minutes_text.unwrap_or("0");
    let minutes = number_of(minutes_digits);
    let is_hour_valid = (1..=HOURS_PER_HALF_DAY).contains(&hour);
    let is_minute_valid = minutes <= LAST_MINUTE;
    if !is_hour_valid || !is_minute_valid {
        return None;
    }
    let hours_of_day = hour % HOURS_PER_HALF_DAY;
    if is_pm {
        let afternoon_hours = hours_of_day + HOURS_PER_HALF_DAY;
        return Some(Clock {
            hours: afternoon_hours,
            minutes,
        });
    }
    Some(Clock {
        hours: hours_of_day,
        minutes,
    })
}

fn clock_of(hours_text: &str, minutes_text: &str) -> Option<Clock> {
    let hours = number_of(hours_text);
    let minutes = number_of(minutes_text);
    let is_hour_valid = hours <= LAST_HOUR;
    let is_minute_valid = minutes <= LAST_MINUTE;
    if !is_hour_valid || !is_minute_valid {
        return None;
    }
    Some(Clock { hours, minutes })
}

/// `3pm`, `at 3:30 pm`, as `\b(?:at\s+)?(\d{1,2})(?::(\d{2}))?\s*(am|pm)\b`.
fn meridiem_time_at(characters: &[char], start: usize) -> Option<FoundTime> {
    let is_word_start = starts_word(characters, start);
    if !is_word_start {
        return None;
    }
    let hour_start = after_at(characters, start);
    let (hour_text, after_hour) = digits_at(characters, hour_start, 2);
    if hour_text.is_empty() {
        return None;
    }
    let (minutes_text, after_minutes) = minutes_at(characters, after_hour);
    let meridiem_start = after_spaces(characters, after_minutes);
    let is_pm = meridiem_at(characters, meridiem_start)?;
    let end = meridiem_start + 2;
    let is_word_end = ends_word(characters, end);
    if !is_word_end {
        return None;
    }
    let minutes_digits = minutes_text.as_deref();
    let clock = meridiem_clock_of(&hour_text, minutes_digits, is_pm);
    let span = Span { start, end };
    Some(FoundTime { span, clock })
}

/// `15:30`, `at 9:05`, as `\b(?:at\s+)?(\d{1,2}):(\d{2})\b`.
fn clock_time_at(characters: &[char], start: usize) -> Option<FoundTime> {
    let is_word_start = starts_word(characters, start);
    if !is_word_start {
        return None;
    }
    let hours_start = after_at(characters, start);
    let (hours_text, after_hours) = digits_at(characters, hours_start, 2);
    if hours_text.is_empty() {
        return None;
    }
    let (minutes_text, end) = minutes_at(characters, after_hours);
    let minutes_text = minutes_text?;
    let is_word_end = ends_word(characters, end);
    if !is_word_end {
        return None;
    }
    let clock = clock_of(&hours_text, &minutes_text);
    let span = Span { start, end };
    Some(FoundTime { span, clock })
}

/// `noon`, `at noon`, as `\b(?:at\s+)?noon\b`.
fn noon_at(characters: &[char], start: usize) -> Option<FoundTime> {
    let is_word_start = starts_word(characters, start);
    if !is_word_start {
        return None;
    }
    let noon_start = after_at(characters, start);
    let has_noon = has_text_at(characters, noon_start, "noon");
    if !has_noon {
        return None;
    }
    let end = noon_start + 4;
    let is_word_end = ends_word(characters, end);
    if !is_word_end {
        return None;
    }
    let span = Span { start, end };
    Some(FoundTime {
        span,
        clock: Some(NOON),
    })
}

/// The first place `find` matches, as `String.match` finds it.
fn first_match(
    characters: &[char],
    find: fn(&[char], usize) -> Option<FoundTime>,
) -> Option<FoundTime> {
    (0..characters.len()).find_map(|start| find(characters, start))
}

fn first_time(characters: &[char]) -> Option<FoundTime> {
    let meridiem = first_match(characters, meridiem_time_at);
    if meridiem.is_some() {
        return meridiem;
    }
    let clock = first_match(characters, clock_time_at);
    if clock.is_some() {
        return clock;
    }
    first_match(characters, noon_at)
}

fn without_span(characters: &[char], span: Span) -> String {
    let before: String = characters[..span.start].iter().collect();
    let after: String = characters[span.end..].iter().collect();
    let joined = format!("{before} {after}");
    collapsed(&joined)
}

fn split_time(text: &str) -> TimeSplit {
    let characters: Vec<char> = text.chars().collect();
    let Some(found) = first_time(&characters) else {
        return TimeSplit {
            rest: text.to_string(),
            clock: None,
            is_broken: false,
        };
    };
    let rest = without_span(&characters, found.span);
    let is_broken = found.clock.is_none();
    TimeSplit {
        rest,
        clock: found.clock,
        is_broken,
    }
}

fn is_digit_t_digit(characters: &[char], index: usize) -> bool {
    let starts_with_digit = is_digit_at(characters, index);
    let has_t = characters.get(index + 1) == Some(&'t');
    let ends_with_digit = is_digit_at(characters, index + 2);
    starts_with_digit && has_t && ends_with_digit
}

/// `14t15` becomes `14 15`, as `/(\d)t(\d)/g` replaces it.
fn split_digit_t_digit(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut spaced = String::new();
    let mut index = 0;
    while index < characters.len() {
        let is_split = is_digit_t_digit(&characters, index);
        if is_split {
            spaced.push(characters[index]);
            spaced.push(' ');
            spaced.push(characters[index + 2]);
            index += 3;
            continue;
        }
        spaced.push(characters[index]);
        index += 1;
    }
    spaced
}

/// Lower case, commas as spaces, single spaces.
fn normalized(text: &str) -> String {
    let lower = text.to_lowercase();
    let without_commas = lower.replace(',', " ");
    let spaced = split_digit_t_digit(&without_commas);
    collapsed(&spaced)
}

fn is_short_number(text: &str) -> bool {
    let length = text.len();
    let is_short = (1..=2).contains(&length);
    let is_digits = text.chars().all(|character| character.is_ascii_digit());
    is_short && is_digits
}

pub fn has_digits_only(text: &str, length: usize) -> bool {
    let is_length = text.len() == length;
    let is_digits = text.chars().all(|character| character.is_ascii_digit());
    is_length && is_digits
}

/// The date, none when it does not exist (31 April) or when JavaScript
/// would read its year as 1900 on.
fn date_of_parts(year: i32, month: u32, day: u32) -> Option<CalendarDate> {
    let is_short_year = (0..FIRST_FULL_YEAR).contains(&year);
    if is_short_year {
        return None;
    }
    CalendarDate::new(year, month, day)
}

/// With no year, `14 dec` typed in November means last year when the
/// field looks back in time.
fn with_past_year(
    this_years_date: CalendarDate,
    month: u32,
    day: u32,
    today: CalendarDate,
) -> Option<CalendarDate> {
    let is_behind = this_years_date <= today;
    if is_behind {
        return Some(this_years_date);
    }
    let last_year = today.year() - 1;
    date_of_parts(last_year, month, day)
}

/// With no year, `14 nov` typed in December means next year, unless the
/// field looks back in time.
fn with_nearest_year(
    month: u32,
    day: u32,
    today: CalendarDate,
    looks_back: bool,
) -> Option<CalendarDate> {
    let this_year = today.year();
    let this_years_date = date_of_parts(this_year, month, day)?;
    if looks_back {
        return with_past_year(this_years_date, month, day, today);
    }
    let is_ahead = this_years_date >= today;
    if is_ahead {
        return Some(this_years_date);
    }
    let next_year = this_year + 1;
    date_of_parts(next_year, month, day)
}

/// The month a word starts (`nov`), from 1 for January.
pub fn month_number_of(word: &str) -> Option<u32> {
    let length = word.chars().count();
    if length < SHORTEST_NAME {
        return None;
    }
    let index = MONTHS.iter().position(|name| name.starts_with(word))?;
    let month_index = index as u32;
    Some(month_index + 1)
}

/// The weekday a word starts (`fri`), 0 for Sunday.
fn weekday_index_of(word: &str) -> Option<u32> {
    let length = word.chars().count();
    if length < SHORTEST_NAME {
        return None;
    }
    let index = WEEKDAYS.iter().position(|name| name.starts_with(word))?;
    let weekday = index as u32;
    Some(weekday)
}

/// `14` or `14th`.
fn day_number_of(word: &str) -> Option<u32> {
    for suffix in ORDINAL_SUFFIXES {
        let Some(digits) = word.strip_suffix(suffix) else {
            continue;
        };
        let is_number = is_short_number(digits);
        if is_number {
            return Some(number_of(digits));
        }
    }
    let is_number = is_short_number(word);
    if !is_number {
        return None;
    }
    Some(number_of(word))
}

/// The next `weekday` from `today`, today itself unless `is_next`.
pub fn weekday_date_of(today: CalendarDate, weekday: u32, is_next: bool) -> CalendarDate {
    let today_weekday = today.weekday();
    let ahead = weekday + DAYS_PER_WEEK;
    let distance = ahead - today_weekday;
    let gap = distance % DAYS_PER_WEEK;
    let is_today = gap == 0;
    let must_be_later = is_next && is_today;
    if must_be_later {
        return today.add_weeks(1);
    }
    let gap_days = i64::from(gap);
    today.add_days(gap_days)
}

pub fn days_per_unit_of(unit: &str) -> i64 {
    if unit.starts_with('w') {
        return DAYS_PER_UNIT_WEEK;
    }
    if unit.starts_with('m') {
        return DAYS_PER_UNIT_MONTH;
    }
    if unit.starts_with('y') {
        return DAYS_PER_UNIT_YEAR;
    }
    DAYS_PER_UNIT_DAY
}

/// `in 3 days`, as `^in (\d+) (days?|d|weeks?|w|months?|years?|y)$`:
/// the amount and the unit.
fn relative_parts_of(text: &str) -> Option<(&str, &str)> {
    let words: Vec<&str> = text.split(' ').collect();
    let [lead, amount, unit] = words.as_slice() else {
        return None;
    };
    let is_in = *lead == "in";
    let has_amount = !amount.is_empty();
    let is_all_digits = amount.chars().all(|character| character.is_ascii_digit());
    let is_unit = RELATIVE_UNITS.contains(unit);
    let is_relative = is_in && has_amount && is_all_digits && is_unit;
    if !is_relative {
        return None;
    }
    Some((*amount, *unit))
}

fn relative_date_of(amount_text: &str, unit: &str, today: CalendarDate) -> Option<CalendarDate> {
    let amount: i64 = amount_text.parse().ok()?;
    let days_per_unit = days_per_unit_of(unit);
    let reach = amount.checked_mul(days_per_unit)?;
    if reach > LONGEST_REACH_DAYS {
        return None;
    }
    if unit.starts_with('w') {
        return Some(today.add_weeks(amount));
    }
    let whole_amount = amount as i32;
    if unit.starts_with('m') {
        return Some(today.add_months(whole_amount));
    }
    if unit.starts_with('y') {
        return Some(today.add_years(whole_amount));
    }
    Some(today.add_days(amount))
}

fn keyword_date_of(text: &str, today: CalendarDate) -> Option<CalendarDate> {
    let date = match text {
        "" | "today" => today,
        "tomorrow" | "tmrw" => today.add_days(1),
        "yesterday" => today.add_days(-1),
        "next week" => today.add_weeks(1),
        "next month" => today.add_months(1),
        _ => return None,
    };
    Some(date)
}

/// `fri`, `this fri`, `next fri`, `on fri`.
fn weekday_phrase_date_of(text: &str, today: CalendarDate) -> Option<CalendarDate> {
    let words: Vec<&str> = text.split(' ').collect();
    let (word, leads) = words.split_last()?;
    let lead = leads.join(" ");
    let has_known_lead = WEEKDAY_LEADS.contains(&lead.as_str());
    if !has_known_lead {
        return None;
    }
    let weekday = weekday_index_of(word)?;
    let is_next = lead == "next";
    Some(weekday_date_of(today, weekday, is_next))
}

/// `2026-11-14`, as `^(\d{4})-(\d{1,2})-(\d{1,2})$`.
fn iso_parts_of(text: &str) -> Option<(i32, u32, u32)> {
    let pieces: Vec<&str> = text.split('-').collect();
    let [year, month, day] = pieces.as_slice() else {
        return None;
    };
    let is_year = has_digits_only(year, 4);
    let is_month = is_short_number(month);
    let is_day = is_short_number(day);
    let is_iso = is_year && is_month && is_day;
    if !is_iso {
        return None;
    }
    let year_number: i32 = year.parse().ok()?;
    let month_number = number_of(month);
    let day_number = number_of(day);
    Some((year_number, month_number, day_number))
}

fn is_numeric_year(text: &str) -> bool {
    let is_long = has_digits_only(text, 4);
    let is_short = has_digits_only(text, 2);
    is_long || is_short
}

/// `14/11`, `14.11.26`, as
/// `^(\d{1,2})[./-](\d{1,2})(?:[./-](\d{4}|\d{2}))?$`: the two numbers and
/// the year as typed.
fn numeric_parts_of(text: &str) -> Option<(u32, u32, Option<&str>)> {
    let pieces: Vec<&str> = text.split(NUMERIC_SEPARATORS).collect();
    let (first, second, year) = match pieces.as_slice() {
        [first, second] => (*first, *second, None),
        [first, second, year] => (*first, *second, Some(*year)),
        _ => return None,
    };
    let is_first = is_short_number(first);
    let is_second = is_short_number(second);
    let is_year = year.is_none_or(is_numeric_year);
    let is_numeric = is_first && is_second && is_year;
    if !is_numeric {
        return None;
    }
    let first_number = number_of(first);
    let second_number = number_of(second);
    Some((first_number, second_number, year))
}

/// A month that cannot be one (14/11 read month first) is taken the other
/// way round.
fn day_and_month_of(first: u32, second: u32, is_day_first: bool) -> DayAndMonth {
    let mut ordered = DayAndMonth {
        day: second,
        month: first,
    };
    if is_day_first {
        ordered = DayAndMonth {
            day: first,
            month: second,
        };
    }
    let is_month_too_large = ordered.month > 12;
    let can_day_be_month = ordered.day <= 12;
    let needs_swap = is_month_too_large && can_day_be_month;
    if needs_swap {
        return DayAndMonth {
            day: ordered.month,
            month: ordered.day,
        };
    }
    ordered
}

/// The year typed: `26` is 2026; none when it is not a number.
fn full_year_of(raw_year: &str) -> Option<i32> {
    let year: i32 = raw_year.parse().ok()?;
    let is_short = raw_year.len() == 2;
    if is_short {
        return Some(CENTURY + year);
    }
    Some(year)
}

fn date_parts_date_of(
    day: u32,
    month: u32,
    raw_year: Option<&str>,
    options: TypedDateOptions,
) -> Option<CalendarDate> {
    let Some(raw_year) = raw_year else {
        return with_nearest_year(month, day, options.today, options.looks_back);
    };
    let year = full_year_of(raw_year)?;
    date_of_parts(year, month, day)
}

/// `14 nov`, `nov 14th`, `14th of nov 2026`.
fn month_name_date_of(text: &str, options: TypedDateOptions) -> Option<CalendarDate> {
    let words: Vec<&str> = text.split(' ').filter(|word| *word != "of").collect();
    let (first, second, third) = match words.as_slice() {
        [first, second] => (*first, *second, None),
        [first, second, third] => (*first, *second, Some(*third)),
        _ => return None,
    };
    let day_first = day_number_of(first);
    let month_second = month_number_of(second);
    if let (Some(day), Some(month)) = (day_first, month_second) {
        return date_parts_date_of(day, month, third, options);
    }
    let month_first = month_number_of(first);
    let day_second = day_number_of(second);
    if let (Some(month), Some(day)) = (month_first, day_second) {
        return date_parts_date_of(day, month, third, options);
    }
    None
}

fn date_of_text(text: &str, options: TypedDateOptions) -> Option<CalendarDate> {
    let today = options.today;
    let keyword = keyword_date_of(text, today);
    if keyword.is_some() {
        return keyword;
    }
    let weekday = weekday_phrase_date_of(text, today);
    if weekday.is_some() {
        return weekday;
    }
    if let Some((amount, unit)) = relative_parts_of(text) {
        return relative_date_of(amount, unit, today);
    }
    if let Some((year, month, day)) = iso_parts_of(text) {
        return date_of_parts(year, month, day);
    }
    if let Some((first, second, raw_year)) = numeric_parts_of(text) {
        let ordered = day_and_month_of(first, second, options.is_day_first);
        return date_parts_date_of(ordered.day, ordered.month, raw_year, options);
    }
    month_name_date_of(text, options)
}

/// Reads `text` as a day, with a time when `with_time` allows one.
pub fn read_typed_date(text: &str, options: TypedDateOptions) -> TypedDateReading {
    let clean = normalized(text);
    if clean.is_empty() {
        return TypedDateReading::Empty;
    }
    let split = split_time(&clean);
    if split.is_broken {
        return TypedDateReading::Unreadable;
    }
    let has_clock = split.clock.is_some();
    let is_time_allowed = options.with_time || !has_clock;
    if !is_time_allowed {
        return TypedDateReading::Unreadable;
    }
    let Some(date) = date_of_text(&split.rest, options) else {
        return TypedDateReading::Unreadable;
    };
    TypedDateReading::Ready(TypedDate {
        date,
        clock: split.clock,
    })
}

fn month_label_of(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    MONTH_LABELS[index as usize]
}

/// `MMM`: `Nov`.
pub fn short_month_label_of(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    SHORT_MONTH_LABELS[index as usize]
}

/// `HH:mm`: `15:00`.
fn clock_text_of(clock: Clock) -> String {
    format!("{:02}:{:02}", clock.hours, clock.minutes)
}

/// The day's text followed by its time, when it has one.
fn with_clock_text(day: String, clock: Option<Clock>) -> String {
    let Some(clock) = clock else {
        return day;
    };
    let time = clock_text_of(clock);
    format!("{day}, {time}")
}

/// `EEEE d MMMM`, with the year (`y`) when it is not this year:
/// `Friday 20 November, 15:00`.
pub fn describe_typed_date(value: TypedDate, today: CalendarDate) -> String {
    let date = value.date;
    let weekday = label_weekday(date);
    let day = date.day();
    let month = month_label_of(date);
    let year = date.year();
    let is_this_year = year == today.year();
    let mut phrase = format!("{weekday} {day} {month}");
    if !is_this_year {
        phrase = format!("{phrase} {year}");
    }
    with_clock_text(phrase, value.clock)
}

/// `d MMM y`, as the field writes a date back: `20 Nov 2026, 15:00`.
pub fn format_typed_date(value: TypedDate) -> String {
    let date = value.date;
    let day = date.day();
    let month = short_month_label_of(date);
    let year = date.year();
    let phrase = format!("{day} {month} {year}");
    with_clock_text(phrase, value.clock)
}
