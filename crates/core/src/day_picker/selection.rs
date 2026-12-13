//! What a click on a day does to the selection, in each mode, as
//! react-day-picker's `useSingle`, `useMulti` and `useRange` do it.
//!
//! Ported from `react-day-picker` 9.14.0, MIT License, Copyright (c)
//! 2014-2025 Giampaolo Bellavite and contributors. THIRD_PARTY_NOTICES.md
//! holds the full notice.

use crate::date::CalendarDate;

use super::{DayPickerMode, DayPickerOptions, Matcher};

/// A span of days, as react-day-picker's `DateRange`: an end is missing
/// while the span is being chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DateRange {
    /// The first day.
    pub from: Option<CalendarDate>,
    /// The last day.
    pub to: Option<CalendarDate>,
}

impl DateRange {
    /// The span from `from` to `to`, both ends known.
    pub fn new(from: CalendarDate, to: CalendarDate) -> Self {
        Self {
            from: Some(from),
            to: Some(to),
        }
    }
}

/// Whether `range` holds `date`, as react-day-picker's `rangeIncludesDate`
/// finds it: a range given backwards is read forwards, and with
/// `exclude_ends` its first and last days are left out.
pub fn range_includes_date(range: &DateRange, date: CalendarDate, exclude_ends: bool) -> bool {
    let margin = i64::from(exclude_ends);
    if let (Some(from), Some(to)) = (range.from, range.to) {
        let is_inverted = to < from;
        let mut first = from;
        let mut last = to;
        if is_inverted {
            first = to;
            last = from;
        }
        let is_after_first = date.days_since(first) >= margin;
        let is_before_last = last.days_since(date) >= margin;
        return is_after_first && is_before_last;
    }
    if exclude_ends {
        return false;
    }
    if let Some(to) = range.to {
        return to == date;
    }
    if let Some(from) = range.from {
        return from == date;
    }
    false
}

fn range_from_day(date: CalendarDate, min: u32) -> DateRange {
    let mut to = Some(date);
    if min > 0 {
        to = None;
    }
    DateRange {
        from: Some(date),
        to,
    }
}

/// The range after a click on `date`, as react-day-picker's `addToRange`
/// gives it. None clears the selection.
pub fn add_to_range(
    date: CalendarDate,
    range: Option<DateRange>,
    min: u32,
    max: u32,
    required: bool,
) -> Option<DateRange> {
    let current = range.unwrap_or_default();
    let next = match (current.from, current.to) {
        (None, None) => Some(range_from_day(date, min)),
        (Some(from), None) => extend_open_range(date, from, min, required),
        (Some(from), Some(to)) => change_full_range(date, from, to, min, required),
        (None, Some(_)) => None,
    };
    let checked = next?;
    let (Some(from), Some(to)) = (checked.from, checked.to) else {
        return Some(checked);
    };
    let span = to.days_since(from);
    let max_days = i64::from(max);
    let min_days = i64::from(min);
    let is_too_long = max > 0 && span > max_days;
    let is_too_short = min > 1 && span < min_days;
    let breaks_limits = is_too_long || is_too_short;
    if breaks_limits {
        return Some(DateRange {
            from: Some(date),
            to: None,
        });
    }
    Some(checked)
}

fn extend_open_range(
    date: CalendarDate,
    from: CalendarDate,
    min: u32,
    required: bool,
) -> Option<DateRange> {
    let is_same_day = from == date;
    if is_same_day {
        if min == 0 {
            return Some(DateRange::new(from, date));
        }
        if required {
            return Some(DateRange {
                from: Some(from),
                to: None,
            });
        }
        return None;
    }
    let is_before = date < from;
    if is_before {
        return Some(DateRange::new(date, from));
    }
    Some(DateRange::new(from, date))
}

fn change_full_range(
    date: CalendarDate,
    from: CalendarDate,
    to: CalendarDate,
    min: u32,
    required: bool,
) -> Option<DateRange> {
    let is_from = from == date;
    let is_to = to == date;
    let is_single_day = is_from && is_to;
    if is_single_day {
        if required {
            return Some(DateRange::new(from, to));
        }
        return None;
    }
    if is_from {
        let mut range = range_from_day(date, min);
        range.from = Some(from);
        return Some(range);
    }
    if is_to {
        return Some(range_from_day(date, min));
    }
    let is_before = date < from;
    if is_before {
        return Some(DateRange::new(date, to));
    }
    Some(DateRange::new(from, date))
}

/// The days a picker holds, in its mode's form.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DaySelection {
    /// `mode="single"`: a day, or none.
    Single(Option<CalendarDate>),
    /// `mode="multiple"`: the days in the order they were chosen.
    Multiple(Vec<CalendarDate>),
    /// `mode="range"`: a span, or none.
    Range(Option<DateRange>),
}

impl DaySelection {
    /// Nothing selected, in `mode`'s form.
    pub fn empty(mode: DayPickerMode) -> Self {
        match mode {
            DayPickerMode::Single => Self::Single(None),
            DayPickerMode::Multiple => Self::Multiple(Vec::new()),
            DayPickerMode::Range => Self::Range(None),
        }
    }

    /// The mode the selection belongs to.
    pub fn mode(&self) -> DayPickerMode {
        match self {
            Self::Single(_) => DayPickerMode::Single,
            Self::Multiple(_) => DayPickerMode::Multiple,
            Self::Range(_) => DayPickerMode::Range,
        }
    }

    /// The day of a single selection.
    pub fn single(&self) -> Option<CalendarDate> {
        match self {
            Self::Single(day) => *day,
            _ => None,
        }
    }

    /// The days of a multiple selection.
    pub fn multiple(&self) -> &[CalendarDate] {
        match self {
            Self::Multiple(days) => days,
            _ => &[],
        }
    }

    /// The span of a range selection.
    pub fn range(&self) -> Option<DateRange> {
        match self {
            Self::Range(range) => *range,
            _ => None,
        }
    }

    /// Whether `date` is selected; a range holds both its ends.
    pub fn is_selected(&self, date: CalendarDate) -> bool {
        match self {
            Self::Single(day) => *day == Some(date),
            Self::Multiple(days) => days.contains(&date),
            Self::Range(range) => {
                let Some(range) = range else {
                    return false;
                };
                range_includes_date(range, date, false)
            }
        }
    }

    /// The selection after a click on `date`. None when the click changes
    /// nothing and react-day-picker calls no `onSelect`: a multiple
    /// selection already at `min` days, or a required one of a single day,
    /// whose day is clicked again.
    pub fn select(&self, date: CalendarDate, options: &DayPickerOptions) -> Option<Self> {
        let required = options.is_required();
        match self {
            Self::Single(day) => {
                let is_same_day = *day == Some(date);
                let clears = !required && is_same_day;
                if clears {
                    return Some(Self::Single(None));
                }
                Some(Self::Single(Some(date)))
            }
            Self::Multiple(days) => select_multiple(days, date, options),
            Self::Range(range) => {
                let next = add_to_range(date, *range, options.min, options.max, required);
                let kept = clear_of_disabled(next, date, options);
                Some(Self::Range(kept))
            }
        }
    }
}

/// Whether `matcher` marks a day from `from` to `to`, as
/// react-day-picker's `rangeContainsModifiers` tests one matcher: a range
/// matcher counts only with both its ends.
fn marks_a_day_between(matcher: &Matcher, from: CalendarDate, to: CalendarDate) -> bool {
    if let Matcher::Range(range) = matcher {
        let has_both_ends = range.from.is_some() && range.to.is_some();
        if !has_both_ends {
            return false;
        }
    }
    let span = to.days_since(from);
    (0..=span).any(|offset| {
        let day = from.add_days(offset);
        matcher.matches(day)
    })
}

/// The range a click gives with `exclude_disabled`: a full range over a
/// disabled day starts again from the clicked day, as `useRange` does.
fn clear_of_disabled(
    range: Option<DateRange>,
    date: CalendarDate,
    options: &DayPickerOptions,
) -> Option<DateRange> {
    if !options.exclude_disabled {
        return range;
    }
    let found = range?;
    let (Some(from), Some(to)) = (found.from, found.to) else {
        return range;
    };
    let holds_disabled = options
        .disabled
        .iter()
        .any(|matcher| marks_a_day_between(matcher, from, to));
    if !holds_disabled {
        return range;
    }
    Some(DateRange {
        from: Some(date),
        to: None,
    })
}

fn select_multiple(
    days: &[CalendarDate],
    date: CalendarDate,
    options: &DayPickerOptions,
) -> Option<DaySelection> {
    let count = days.len();
    let is_selected = days.contains(&date);
    if is_selected {
        let is_at_min = count == options.min as usize;
        if is_at_min {
            return None;
        }
        let keeps_last = options.is_required() && count == 1;
        if keeps_last {
            return None;
        }
        let rest: Vec<CalendarDate> = days.iter().copied().filter(|day| *day != date).collect();
        return Some(DaySelection::Multiple(rest));
    }
    let is_at_max = count == options.max as usize;
    if is_at_max {
        return Some(DaySelection::Multiple(vec![date]));
    }
    let mut more = days.to_vec();
    more.push(date);
    Some(DaySelection::Multiple(more))
}
