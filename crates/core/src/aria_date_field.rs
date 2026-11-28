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
//! ```
//! use ndekoui_core::aria_date_field::{DateFieldState, FieldKind, SegmentKind};
//! use ndekoui_core::date::CalendarDate;
//!
//! let today = CalendarDate::new(2026, 11, 20).unwrap();
//! let mut state = DateFieldState::new(FieldKind::Date, None, today);
//! let typed = state.type_text(SegmentKind::Month, "", "1");
//! assert_eq!(typed.entered, "1");
//! assert!(!typed.focus_next);
//! assert_eq!(state.segments()[0].text, "1");
//! ```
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
use crate::date_format::month_name;
use draft::{Draft, Era, Moment};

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

    /// How far Page Up and Page Down move the segment (`PAGE_STEP`).
    fn page_step(self) -> i32 {
        match self {
            Self::Year => 5,
            Self::Month => 2,
            Self::Day => 7,
            Self::Hour => 2,
            Self::Minute => 15,
            _ => 1,
        }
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

/// One segment as the field shows it (React Aria's `DateSegment`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldSegment {
    /// What the segment holds.
    pub kind: SegmentKind,
    /// The text it shows: its value, or its placeholder while it is empty.
    pub text: String,
    /// Its value (`aria-valuenow`), when it has one.
    pub value: Option<i32>,
    /// Its smallest value (`aria-valuemin`), for an editable segment.
    pub min: Option<i32>,
    /// Its largest value (`aria-valuemax`), for an editable segment.
    pub max: Option<i32>,
    /// Whether it is empty and shows its placeholder (`data-placeholder`).
    pub is_placeholder: bool,
    /// What it shows while empty.
    pub placeholder: String,
    /// Whether it can be edited: every segment but the literals.
    pub is_editable: bool,
    /// What a screen reader reads for it (`aria-valuetext`).
    pub value_text: String,
}

/// The value after a change, for `onChange`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueChange(pub Option<FieldValue>);

/// What typing into a segment did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    /// The keys the segment keeps for the next key (`enteredKeys`).
    pub entered: String,
    /// Whether the focus moves on to the next segment.
    pub focus_next: bool,
    /// The new value, when the value changed.
    pub change: Option<ValueChange>,
}

/// What Backspace or Delete did in a segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Erased {
    /// The keys the segment keeps, when they changed.
    pub entered: Option<String>,
    /// Whether the focus moves back to the previous segment.
    pub focus_previous: bool,
    /// The new value, when the value changed.
    pub change: Option<ValueChange>,
}

/// What screen readers read for an empty segment.
pub const EMPTY_TEXT: &str = "Empty";

/// The placeholder of an empty time segment: two en dashes.
const TIME_PLACEHOLDER: &str = "\u{2013}\u{2013}";

/// Starts the left-to-right isolate around a time.
const LEFT_TO_RIGHT_ISOLATE: &str = "\u{2066}";

/// Ends the left-to-right isolate around a time.
const POP_DIRECTIONAL_ISOLATE: &str = "\u{2069}";

/// The last hour of a 12-hour clock.
const LAST_HOUR: i32 = 12;

/// End puts a 12-hour clock at 11, Home at 12 (`incrementToMax`).
const HOUR_AT_END: i32 = 11;

/// The largest year React Aria lets a segment reach.
const MAX_YEAR: i32 = 9999;

/// What a field shows and holds (React Stately's `DateFieldState`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateFieldState {
    kind: FieldKind,
    value: Option<Moment>,
    draft: Draft,
    placeholder: Moment,
}

impl DateFieldState {
    /// A field of `kind` showing `value`, `today` standing for the parts
    /// the user has not typed yet.
    pub fn new(kind: FieldKind, value: Option<FieldValue>, today: CalendarDate) -> Self {
        let placeholder = Moment::midnight(today);
        let value = value.map(|value| Moment::of_value(value, today));
        let draft = Draft::of_value(kind, value);
        Self {
            kind,
            value,
            draft,
            placeholder,
        }
    }

    /// What the field edits.
    pub fn kind(&self) -> FieldKind {
        self.kind
    }

    /// The field's value.
    pub fn value(&self) -> Option<FieldValue> {
        let value = self.value?;
        Some(value.field_value(self.kind))
    }

    /// Takes `today` as the day empty parts stand for.
    pub fn set_today(&mut self, today: CalendarDate) {
        self.placeholder = Moment::midnight(today);
    }

    /// Shows `value`, given from outside (a controlled field). The draft
    /// starts again from it, as React Stately does when the prop changes.
    pub fn replace_value(&mut self, value: Option<FieldValue>) {
        let today = self.placeholder.date();
        let value = value.map(|value| Moment::of_value(value, today));
        let is_same = value == self.value;
        if is_same {
            return;
        }
        self.value = value;
        self.draft = Draft::of_value(self.kind, value);
    }

    /// The parts that make a value whole (`displaySegments`).
    fn value_segments(&self) -> &'static [SegmentKind] {
        match self.kind {
            FieldKind::Date => &[
                SegmentKind::Era,
                SegmentKind::Year,
                SegmentKind::Month,
                SegmentKind::Day,
            ],
            FieldKind::Time => &[
                SegmentKind::Hour,
                SegmentKind::DayPeriod,
                SegmentKind::Minute,
            ],
        }
    }

    /// The value the draft stands for, empty parts taken from the value or
    /// the placeholder (`dateValue`).
    fn shown_moment(&self) -> Moment {
        let base = self.value.unwrap_or(self.placeholder);
        self.draft.to_moment(self.kind, base)
    }

    /// Takes `next` as the draft, and the value when it is whole and valid
    /// (`setValue`).
    fn apply(&mut self, next: Draft) -> Option<ValueChange> {
        let segments = self.value_segments();
        let is_cleared = next.is_cleared(segments);
        if is_cleared {
            self.draft = Draft::default();
            return self.take_value(None);
        }
        let is_complete = next.is_complete(segments);
        if is_complete {
            let base = self.value.unwrap_or(self.placeholder);
            let moment = next.to_moment(self.kind, base);
            let is_valid = next.matches(moment, segments);
            let is_new = self.value != Some(moment);
            let takes_value = is_valid && is_new;
            if takes_value {
                self.draft = Draft::of_value(self.kind, Some(moment));
                return self.take_value(Some(moment));
            }
        }
        self.draft = next;
        None
    }

    /// Sets the value, saying whether it changed.
    fn take_value(&mut self, value: Option<Moment>) -> Option<ValueChange> {
        let before = self.value();
        self.value = value;
        let after = self.value();
        let has_changed = before != after;
        has_changed.then_some(ValueChange(after))
    }

    /// Moves `kind` by `amount`, an empty segment taking the placeholder.
    fn adjust(&mut self, kind: SegmentKind, amount: i32) -> Option<ValueChange> {
        let next = self.draft.cycle(kind, amount, self.placeholder);
        self.apply(next)
    }

    /// Arrow Up.
    pub fn increment(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        self.adjust(kind, 1)
    }

    /// Arrow Down.
    pub fn decrement(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        self.adjust(kind, -1)
    }

    /// Page Up.
    pub fn increment_page(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        let step = kind.page_step();
        self.adjust(kind, step)
    }

    /// Page Down.
    pub fn decrement_page(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        let step = kind.page_step();
        self.adjust(kind, -step)
    }

    /// End: the segment's largest value.
    pub fn increment_to_max(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        let is_hour = kind == SegmentKind::Hour;
        let mut target = self.draft.limits(kind).1;
        if is_hour {
            target = HOUR_AT_END;
        }
        self.set_segment(kind, target)
    }

    /// Home: the segment's smallest value.
    pub fn decrement_to_min(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        let is_hour = kind == SegmentKind::Hour;
        let mut target = self.draft.limits(kind).0;
        if is_hour {
            target = LAST_HOUR;
        }
        self.set_segment(kind, target)
    }

    /// Gives `kind` the value `value`.
    pub fn set_segment(&mut self, kind: SegmentKind, value: i32) -> Option<ValueChange> {
        let next = self.draft.set(kind, value, self.placeholder);
        self.apply(next)
    }

    /// Empties `kind`.
    pub fn clear_segment(&mut self, kind: SegmentKind) -> Option<ValueChange> {
        let mut next = self.draft;
        let is_literal = kind == SegmentKind::Literal;
        if !is_literal {
            next = self.draft.clear(kind);
        }
        self.apply(next)
    }

    /// On leaving the field, a whole draft becomes the value, a day past
    /// the month's end brought back into it (`confirmPlaceholder`).
    pub fn confirm_placeholder(&mut self) -> Option<ValueChange> {
        let segments = self.value_segments();
        let is_complete = self.draft.is_complete(segments);
        if !is_complete {
            return None;
        }
        let moment = self.shown_moment();
        let is_new = self.value != Some(moment);
        let mut change = None;
        if is_new {
            change = self.take_value(Some(moment));
        }
        self.draft = Draft::of_value(self.kind, self.value);
        change
    }

    /// The segments, in the order the field shows them.
    pub fn segments(&self) -> Vec<FieldSegment> {
        match self.kind {
            FieldKind::Date => self.date_segments(),
            FieldKind::Time => self.time_segments(),
        }
    }

    /// `M/D/YYYY`, with the era after the year before the common era.
    fn date_segments(&self) -> Vec<FieldSegment> {
        let moment = self.shown_moment();
        let month = self.editable(SegmentKind::Month, moment);
        let day = self.editable(SegmentKind::Day, moment);
        let year = self.editable(SegmentKind::Year, moment);
        let mut segments = vec![month, literal("/"), day, literal("/"), year];
        let shows_era = self.draft.era() == Some(Era::BeforeCommonEra);
        if shows_era {
            segments.push(literal(" "));
            let era = self.editable(SegmentKind::Era, moment);
            segments.push(era);
        }
        segments
    }

    /// `h:mm AM`, the hour and minute in a left-to-right isolate.
    fn time_segments(&self) -> Vec<FieldSegment> {
        let moment = self.shown_moment();
        let hour = self.editable(SegmentKind::Hour, moment);
        let minute = self.editable(SegmentKind::Minute, moment);
        let day_period = self.editable(SegmentKind::DayPeriod, moment);
        vec![
            literal(LEFT_TO_RIGHT_ISOLATE),
            hour,
            literal(":"),
            minute,
            literal(POP_DIRECTIONAL_ISOLATE),
            literal(" "),
            day_period,
        ]
    }

    /// An editable segment of `kind`, `moment` being the shown value.
    fn editable(&self, kind: SegmentKind, moment: Moment) -> FieldSegment {
        let value = self.draft.get(kind);
        let formatted = formatted_part(kind, value, moment);
        let placeholder = placeholder_of(kind, &formatted);
        let is_placeholder = value.is_none();
        let mut text = formatted;
        if is_placeholder {
            text = placeholder.clone();
        }
        let (min, max) = self.draft.limits(kind);
        let value_text = value_text_of(kind, &text, is_placeholder, moment);
        FieldSegment {
            kind,
            text,
            value: self.draft.limit_value(kind),
            min: Some(min),
            max: Some(max),
            is_placeholder,
            placeholder,
            is_editable: true,
            value_text,
        }
    }

    /// The segment of `kind`, when the field shows one.
    fn segment_of(&self, kind: SegmentKind) -> Option<FieldSegment> {
        let segments = self.segments();
        segments.into_iter().find(|segment| segment.kind == kind)
    }

    /// Types `key` into `kind`, `entered` being the keys it kept so far
    /// (`onInput`).
    pub fn type_text(&mut self, kind: SegmentKind, entered: &str, key: &str) -> Typed {
        let unchanged = Typed {
            entered: entered.to_string(),
            focus_next: false,
            change: None,
        };
        match kind {
            SegmentKind::DayPeriod => self.type_day_period(key, unchanged),
            SegmentKind::Era => self.type_era(key, unchanged),
            SegmentKind::Literal => unchanged,
            _ => self.type_number(kind, entered, key, unchanged),
        }
    }

    /// `a` for AM, `p` for PM, then on to the next segment.
    fn type_day_period(&mut self, key: &str, unchanged: Typed) -> Typed {
        let Some(period) = day_period_typed(key) else {
            return unchanged;
        };
        let change = self.set_segment(SegmentKind::DayPeriod, period);
        Typed {
            entered: unchanged.entered,
            focus_next: true,
            change,
        }
    }

    /// `b` for BC, `a` for AD, then on to the next segment.
    fn type_era(&mut self, key: &str, unchanged: Typed) -> Typed {
        let Some(era) = era_typed(key) else {
            return unchanged;
        };
        let change = self.set_segment(SegmentKind::Era, era.index());
        Typed {
            entered: unchanged.entered,
            focus_next: true,
            change,
        }
    }

    /// Digits, which build the number and move on once no other digit fits.
    fn type_number(
        &mut self,
        kind: SegmentKind,
        entered: &str,
        key: &str,
        unchanged: Typed,
    ) -> Typed {
        let typed = format!("{entered}{key}");
        let is_number = is_partial_number(&typed);
        if !is_number {
            return unchanged;
        }
        let Some(number) = parse_number(&typed) else {
            return unchanged;
        };
        let max = self.draft.limits(kind).1;
        let mut segment_value = number;
        let is_too_big = number > i64::from(max);
        if is_too_big {
            let Some(key_number) = parse_number(key) else {
                return unchanged;
            };
            segment_value = key_number;
        }
        let Ok(segment_value) = i32::try_from(segment_value) else {
            return unchanged;
        };
        let change = self.set_segment(kind, segment_value);
        let next_digit_overflows = number.saturating_mul(10) > i64::from(max);
        let max_length = max.to_string().len();
        let is_long_enough = typed.chars().count() >= max_length;
        let focus_next = next_digit_overflows || is_long_enough;
        let mut kept = typed;
        if focus_next {
            kept = String::new();
        }
        Typed {
            entered: kept,
            focus_next,
            change,
        }
    }

    /// Backspace or Delete in `kind` (`backspace`): drops the last digit,
    /// empties a word segment, and moves back from an empty segment.
    pub fn erase(&mut self, kind: SegmentKind) -> Erased {
        let mut erased = Erased {
            entered: None,
            focus_previous: false,
            change: None,
        };
        let Some(segment) = self.segment_of(kind) else {
            return erased;
        };
        let shows_placeholder = segment.text == segment.placeholder;
        if shows_placeholder {
            erased.focus_previous = true;
        }
        let is_number = is_partial_number(&segment.text);
        let erases_digit = is_number && !segment.is_placeholder;
        if erases_digit {
            let mut kept = drop_last_char(&segment.text);
            let parsed = parse_number(&kept);
            let is_zero = parsed == Some(0);
            if is_zero {
                kept = String::new();
            }
            erased.change = self.keep_digits(kind, parsed, &kept);
            erased.entered = Some(kept);
            return erased;
        }
        let is_word = matches!(kind, SegmentKind::DayPeriod | SegmentKind::Era);
        if is_word {
            erased.change = self.clear_segment(kind);
        }
        erased
    }

    /// Sets `kind` to the digits left after an erase, or empties it when
    /// none are left.
    fn keep_digits(
        &mut self,
        kind: SegmentKind,
        parsed: Option<i64>,
        kept: &str,
    ) -> Option<ValueChange> {
        let is_empty = kept.is_empty();
        let Some(number) = parsed else {
            return self.clear_segment(kind);
        };
        if is_empty {
            return self.clear_segment(kind);
        }
        let number = i32::try_from(number).unwrap_or(i32::MAX);
        self.set_segment(kind, number)
    }

    /// Whether `deleteContentBackward` erases in `kind`: only while its text
    /// is a number.
    pub fn erases_on_delete_input(&self, kind: SegmentKind) -> bool {
        let Some(segment) = self.segment_of(kind) else {
            return false;
        };
        is_partial_number(&segment.text)
    }

    /// The field's description for screen readers, once it has a value:
    /// `Selected Date: December 25, 2026`.
    pub fn description(&self) -> String {
        let Some(value) = self.value() else {
            return String::new();
        };
        match value {
            FieldValue::Date(date) => {
                let month = month_name(date);
                let day = date.day();
                let year = date.year();
                format!("Selected Date: {month} {day}, {year}")
            }
            FieldValue::Time(time) => {
                let hour = twelve_hour(time.hour() as i32);
                let minute = time.minute();
                let period = day_period_name(time.hour() as i32);
                format!("Selected Time: {hour}:{minute:02} {period}")
            }
        }
    }

    /// The value of the field's hidden input: `2026-12-25` or `09:05:00`.
    pub fn input_value(&self) -> String {
        let Some(value) = self.value() else {
            return String::new();
        };
        match value {
            FieldValue::Date(date) => date.iso_string(),
            FieldValue::Time(time) => time.iso_string(),
        }
    }
}

/// A literal segment.
fn literal(text: &str) -> FieldSegment {
    FieldSegment {
        kind: SegmentKind::Literal,
        text: text.to_string(),
        value: None,
        min: None,
        max: None,
        is_placeholder: false,
        placeholder: String::new(),
        is_editable: false,
        value_text: String::new(),
    }
}

/// The text of `kind`, as `formatToParts` writes `moment`, the draft's
/// own number taking the place of the year, month, day and hour.
fn formatted_part(kind: SegmentKind, value: Option<i32>, moment: Moment) -> String {
    let own = value.unwrap_or(0);
    match kind {
        SegmentKind::Year | SegmentKind::Month | SegmentKind::Day | SegmentKind::Hour => {
            own.to_string()
        }
        SegmentKind::Minute => format!("{:02}", moment.minute()),
        SegmentKind::DayPeriod => day_period_name(moment.hour() as i32).to_string(),
        SegmentKind::Era => moment.era().short_name().to_string(),
        SegmentKind::Literal => String::new(),
    }
}

/// What `kind` shows while empty (`getPlaceholder`).
fn placeholder_of(kind: SegmentKind, formatted: &str) -> String {
    match kind {
        SegmentKind::Year => "yyyy".to_string(),
        SegmentKind::Month => "mm".to_string(),
        SegmentKind::Day => "dd".to_string(),
        SegmentKind::Era | SegmentKind::DayPeriod => formatted.to_string(),
        _ => TIME_PLACEHOLDER.to_string(),
    }
}

/// The `aria-valuetext` of a segment showing `text`.
fn value_text_of(kind: SegmentKind, text: &str, is_placeholder: bool, moment: Moment) -> String {
    if is_placeholder {
        return EMPTY_TEXT.to_string();
    }
    let read = match kind {
        SegmentKind::Month => month_text(text, moment),
        SegmentKind::Hour => hour_text(moment),
        _ => text.to_string(),
    };
    read.replacen('-', "\u{2212}", 1)
}

/// The month's number and name: `12 – December`.
fn month_text(text: &str, moment: Moment) -> String {
    let name = month_name(moment.date());
    let is_name = text == name;
    if is_name {
        return name.to_string();
    }
    format!("{text} \u{2013} {name}")
}

/// The hour as `{ hour: 'numeric', hour12: true }` reads it: `12 AM`.
fn hour_text(moment: Moment) -> String {
    let hour = moment.hour() as i32;
    let shown = twelve_hour(hour);
    let period = day_period_name(hour);
    format!("{shown} {period}")
}

/// `hour` of a 24-hour day on a 12-hour clock: 12 for 0 and 12.
fn twelve_hour(hour: i32) -> i32 {
    let rest = hour % 12;
    let is_twelve = rest == 0;
    if is_twelve {
        return LAST_HOUR;
    }
    rest
}

/// `AM` before noon, `PM` from noon.
fn day_period_name(hour: i32) -> &'static str {
    let is_afternoon = hour >= 12;
    if is_afternoon {
        return "PM";
    }
    "AM"
}

/// The day period a key picks: 0 for AM, 1 for PM.
fn day_period_typed(key: &str) -> Option<i32> {
    let starts_am = starts_with_letters("AM", key);
    if starts_am {
        return Some(0);
    }
    let starts_pm = starts_with_letters("PM", key);
    starts_pm.then_some(1)
}

/// The era a key picks from its narrow names, `B` and `A`.
fn era_typed(key: &str) -> Option<Era> {
    let starts_bc = starts_with_letters("B", key);
    if starts_bc {
        return Some(Era::BeforeCommonEra);
    }
    let starts_ad = starts_with_letters("A", key);
    starts_ad.then_some(Era::CommonEra)
}

/// Whether `text` starts with `typed`, case aside (`sensitivity: 'base'`).
fn starts_with_letters(text: &str, typed: &str) -> bool {
    let is_empty = typed.is_empty();
    if is_empty {
        return false;
    }
    let text = text.to_lowercase();
    let typed = typed.to_lowercase();
    text.starts_with(&typed)
}

/// Whether `text` could be the start of a whole number: digits only.
fn is_partial_number(text: &str) -> bool {
    text.chars().all(|character| character.is_ascii_digit())
}

/// `text` as a whole number, `None` when it holds no digit.
fn parse_number(text: &str) -> Option<i64> {
    let is_empty = text.is_empty();
    if is_empty {
        return None;
    }
    text.parse().ok()
}

/// `text` without its last character.
fn drop_last_char(text: &str) -> String {
    let mut characters: Vec<char> = text.chars().collect();
    characters.pop();
    characters.into_iter().collect()
}

#[cfg(test)]
mod tests;
