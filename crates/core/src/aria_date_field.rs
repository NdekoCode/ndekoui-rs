//! React Aria's `DateField` and `TimeField` without the page, for `en-US`:
//! the value being typed ([`DateFieldState`]), the segments it shows
//! ([`FieldSegment`]), what the keys do ([`segment_key`], [`group_key`]),
//! typing and erasing a segment ([`DateFieldState::type_text`],
//! [`DateFieldState::erase`]) and the field's labels.
//!
//! A date field edits a day (`granularity: 'day'`), a time field a time of
//! day to the minute, on a 12-hour clock. The flavours keep the state and
//! the keys typed into the focused segment, and ask these functions what
//! they become.
//!
//! Ported from `react-stately` 3.51.0 (`useDateFieldState`,
//! `useTimeFieldState`, `IncompleteDate`, `placeholders`) and `react-aria`
//! 3.53.1 (`useDateField`, `useDateSegment`, `useDatePickerGroup`,
//! `useSpinButton`), Apache License 2.0, Copyright 2020 Adobe.
//! THIRD_PARTY_NOTICES.md holds the notice.

mod draft;
mod keys;

pub use keys::{GroupKey, KeyModifiers, SegmentKey, group_key, segment_key};

use crate::date::CalendarDate;
/// What a field edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldKind {
    /// A day: month, day and year.
    Date,
    /// A time of day: hour, minute and AM or PM.
    Time,
}

/// A segment's part of the value, as React Aria's `data-type` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SegmentKind {
    /// The era, shown only before the common era.
    Era,
    /// The year.
    Year,
    /// The month.
    Month,
    /// The day of the month.
    Day,
    /// The hour, from 1 to 12.
    Hour,
    /// AM or PM.
    DayPeriod,
    /// The minute.
    Minute,
    /// Text between segments, which cannot be edited.
    Literal,
}

impl SegmentKind {
    /// The segment's `data-type`.
    pub fn data_type(self) -> &'static str {
        match self {
            Self::Era => "era",
            Self::Year => "year",
            Self::Month => "month",
            Self::Day => "day",
            Self::Hour => "hour",
            Self::DayPeriod => "dayPeriod",
            Self::Minute => "minute",
            Self::Literal => "literal",
        }
    }

    /// The segment's name, as `Intl.DisplayNames` writes it for
    /// `dateTimeField`: what its `aria-label` starts with.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Era => "era",
            Self::Year => "year",
            Self::Month => "month",
            Self::Day => "day",
            Self::Hour => "hour",
            Self::DayPeriod => "AM/PM",
            Self::Minute => "minute",
            Self::Literal => "",
        }
    }

    /// Whether the segment takes digits (`inputMode: 'numeric'`).
    pub fn is_numeric(self) -> bool {
        let is_word = matches!(self, Self::Era | Self::DayPeriod | Self::Literal);
        !is_word
    }
}

/// A time of day, to the minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeValue {
    hour: u32,
    minute: u32,
}

impl TimeValue {
    /// The time `hour`:`minute`, the hour from 0 to 23, or `None` when
    /// either is out of range.
    pub fn new(hour: u32, minute: u32) -> Option<Self> {
        let is_hour = hour < 24;
        let is_minute = minute < 60;
        let is_valid = is_hour && is_minute;
        is_valid.then_some(Self { hour, minute })
    }

    /// The hour, from 0 to 23.
    pub fn hour(self) -> u32 {
        self.hour
    }

    /// The minute.
    pub fn minute(self) -> u32 {
        self.minute
    }

    /// The time as `Time.toString` writes it: `09:05:00`.
    pub fn iso_string(self) -> String {
        format!("{:02}:{:02}:00", self.hour, self.minute)
    }
}

/// A field's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldValue {
    /// A date field's day.
    Date(CalendarDate),
    /// A time field's time.
    Time(TimeValue),
}

/// The largest year React Aria lets a segment reach.
const MAX_YEAR: i32 = 9999;

#[cfg(test)]
mod tests;
