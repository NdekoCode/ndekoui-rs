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

mod keys;

pub use keys::{GroupKey, KeyModifiers, SegmentKey, group_key, segment_key};

#[cfg(test)]
mod tests;
