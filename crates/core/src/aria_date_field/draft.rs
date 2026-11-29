//! The value while it is being typed, each part empty or set (React
//! Stately's `IncompleteDate`), and the whole value it stands for.

use super::{FieldValue, MAX_YEAR, SegmentKind, TimeValue};
use crate::date::{CalendarDate, days_in_month};

/// The parts a field holds, and the clock of its hour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Layout {
    /// The era, year, month and day.
    pub(super) has_date: bool,
    /// The hour, with its day period on a 12-hour clock.
    pub(super) has_hour: bool,
    /// The minute.
    pub(super) has_minute: bool,
    /// The hour runs from 1 to 12 with AM or PM, else from 0 to 23.
    pub(super) is_twelve_hour: bool,
}

impl Layout {
    /// The parts that make a value whole (`displaySegments`).
    pub(super) fn value_segments(self) -> Vec<SegmentKind> {
        let mut segments = Vec::new();
        if self.has_date {
            segments.extend([
                SegmentKind::Era,
                SegmentKind::Year,
                SegmentKind::Month,
                SegmentKind::Day,
            ]);
        }
        if self.has_hour {
            segments.push(SegmentKind::Hour);
        }
        let has_day_period = self.has_hour && self.is_twelve_hour;
        if has_day_period {
            segments.push(SegmentKind::DayPeriod);
        }
        if self.has_minute {
            segments.push(SegmentKind::Minute);
        }
        segments
    }
}

/// An era of the Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Era {
    /// Before the common era, `BC`.
    BeforeCommonEra,
    /// The common era, `AD`.
    CommonEra,
}

impl Era {
    /// The era's place in `getEras()`: 0 for BC, 1 for AD.
    pub(super) fn index(self) -> i32 {
        match self {
            Self::BeforeCommonEra => 0,
            Self::CommonEra => 1,
        }
    }

    /// The era at `index`, AD past BC.
    fn of_index(index: i32) -> Self {
        let is_first = index <= 0;
        if is_first {
            return Self::BeforeCommonEra;
        }
        Self::CommonEra
    }

    /// The era as `{ era: 'short' }` writes it.
    pub(super) fn short_name(self) -> &'static str {
        match self {
            Self::BeforeCommonEra => "BC",
            Self::CommonEra => "AD",
        }
    }

    /// The other era.
    fn other(self) -> Self {
        match self {
            Self::BeforeCommonEra => Self::CommonEra,
            Self::CommonEra => Self::BeforeCommonEra,
        }
    }
}

/// A whole value: a day of an era and a time of that day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Moment {
    era: Era,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
}

impl Moment {
    /// Midnight on `date`.
    pub(super) fn midnight(date: CalendarDate) -> Self {
        let year = date.year();
        let is_before_common_era = year <= 0;
        let mut era = Era::CommonEra;
        let mut era_year = year;
        if is_before_common_era {
            era = Era::BeforeCommonEra;
            era_year = 1 - year;
        }
        Self {
            era,
            year: era_year,
            month: date.month(),
            day: date.day(),
            hour: 0,
            minute: 0,
        }
    }

    /// `value`, a time standing on `today`.
    pub(super) fn of_value(value: FieldValue, today: CalendarDate) -> Self {
        match value {
            FieldValue::Date(date) => Self::midnight(date),
            FieldValue::Time(time) => Self::midnight(today).at(time),
            FieldValue::DateTime(date, time) => Self::midnight(date).at(time),
        }
    }

    /// The moment on the same day at `time`.
    fn at(mut self, time: TimeValue) -> Self {
        self.hour = time.hour();
        self.minute = time.minute();
        self
    }

    /// The year counted from the start of the common era, 0 for 1 BC.
    fn extended_year(self) -> i32 {
        match self.era {
            Era::BeforeCommonEra => 1 - self.year,
            Era::CommonEra => self.year,
        }
    }

    /// The day.
    pub(super) fn date(self) -> CalendarDate {
        let year = self.extended_year();
        let day = CalendarDate::new(year, self.month, self.day);
        day.unwrap_or_else(|| CalendarDate::from_days_since_epoch(0))
    }

    /// The era.
    pub(super) fn era(self) -> Era {
        self.era
    }

    /// The hour, from 0 to 23.
    pub(super) fn hour(self) -> u32 {
        self.hour
    }

    /// The minute.
    pub(super) fn minute(self) -> u32 {
        self.minute
    }

    /// The value a field of `layout` holds.
    pub(super) fn field_value(self, layout: Layout) -> FieldValue {
        let time = TimeValue {
            hour: self.hour,
            minute: self.minute,
        };
        let has_time = layout.has_hour;
        if !layout.has_date {
            return FieldValue::Time(time);
        }
        if !has_time {
            return FieldValue::Date(self.date());
        }
        FieldValue::DateTime(self.date(), time)
    }

    /// The part of `kind`, as a draft holds it.
    fn part(self, kind: SegmentKind) -> Option<i32> {
        match kind {
            SegmentKind::Era => Some(self.era.index()),
            SegmentKind::Year => Some(self.year),
            SegmentKind::Month => Some(self.month as i32),
            SegmentKind::Day => Some(self.day as i32),
            SegmentKind::Hour => Some(self.hour as i32),
            SegmentKind::Minute => Some(self.minute as i32),
            SegmentKind::DayPeriod | SegmentKind::Literal => None,
        }
    }

    /// Brings each part into its range (`constrain`).
    fn constrain(mut self) -> Self {
        self.year = self.year.clamp(1, MAX_YEAR);
        self.month = self.month.clamp(1, 12);
        let year = self.extended_year();
        let last_day = days_in_month(year, self.month);
        self.day = self.day.clamp(1, last_day);
        self.hour = self.hour.min(23);
        self.minute = self.minute.min(59);
        self
    }
}

/// The parts typed so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Draft {
    /// The hour runs from 1 to 12 with a day period, else from 0 to 23.
    is_twelve_hour: bool,
    era: Option<Era>,
    year: Option<i32>,
    month: Option<i32>,
    day: Option<i32>,
    hour: Option<i32>,
    day_period: Option<i32>,
    minute: Option<i32>,
}

impl Draft {
    /// A draft with every part empty.
    pub(super) fn empty(layout: Layout) -> Self {
        Self {
            is_twelve_hour: layout.is_twelve_hour,
            ..Self::default()
        }
    }

    /// The parts of `value` a field of `layout` shows, the hour on its
    /// clock.
    pub(super) fn of_value(layout: Layout, value: Option<Moment>) -> Self {
        let mut draft = Self::empty(layout);
        let Some(value) = value else {
            return draft;
        };
        if layout.has_date {
            draft.era = Some(value.era);
            draft.year = Some(value.year);
            draft.month = Some(value.month as i32);
            draft.day = Some(value.day as i32);
        }
        if layout.has_hour {
            let (day_period, hour) = draft.on_clock(value.hour as i32);
            draft.hour = Some(hour);
            draft.day_period = day_period;
        }
        if layout.has_minute {
            draft.minute = Some(value.minute as i32);
        }
        draft
    }

    /// `hour` of a day on the draft's clock: its day period, none on a
    /// 24-hour clock, and the hour it shows (`toHourCycle`).
    pub(super) fn on_clock(&self, hour: i32) -> (Option<i32>, i32) {
        if !self.is_twelve_hour {
            return (None, hour);
        }
        let (day_period, shown) = to_twelve_hour(hour);
        (Some(day_period), shown)
    }

    /// The era.
    pub(super) fn era(&self) -> Option<Era> {
        self.era
    }

    /// The part of `kind`, the era as its index.
    pub(super) fn get(&self, kind: SegmentKind) -> Option<i32> {
        match kind {
            SegmentKind::Era => self.era.map(Era::index),
            SegmentKind::Year => self.year,
            SegmentKind::Month => self.month,
            SegmentKind::Day => self.day,
            SegmentKind::Hour => self.hour,
            SegmentKind::DayPeriod => self.day_period,
            SegmentKind::Minute => self.minute,
            SegmentKind::Literal => None,
        }
    }

    /// Sets the part of `kind`.
    fn put(&mut self, kind: SegmentKind, value: Option<i32>) {
        match kind {
            SegmentKind::Era => self.era = value.map(Era::of_index),
            SegmentKind::Year => self.year = value,
            SegmentKind::Month => self.month = value,
            SegmentKind::Day => self.day = value,
            SegmentKind::Hour => self.hour = value,
            SegmentKind::DayPeriod => self.day_period = value,
            SegmentKind::Minute => self.minute = value,
            SegmentKind::Literal => {}
        }
    }

    /// The smallest and largest value of `kind` (`getSegmentLimits`).
    pub(super) fn limits(&self, kind: SegmentKind) -> (i32, i32) {
        match kind {
            SegmentKind::Era => (0, 1),
            SegmentKind::Year => (1, MAX_YEAR),
            SegmentKind::Month => (1, 12),
            SegmentKind::Day => (1, 31),
            SegmentKind::Hour => self.hour_limits(),
            SegmentKind::DayPeriod => (0, 1),
            SegmentKind::Minute => (0, 59),
            SegmentKind::Literal => (0, 0),
        }
    }

    /// The draft with the hour, its day period and, for `layout`, the
    /// minute of `time`.
    pub(super) fn with_time_of_day(&self, time: TimeValue, layout: Layout) -> Self {
        let mut next = *self;
        let (day_period, hour) = self.on_clock(time.hour() as i32);
        next.hour = Some(hour);
        next.day_period = day_period;
        if layout.has_minute {
            next.minute = Some(time.minute() as i32);
        }
        next
    }

    /// The smallest and largest hour on the draft's clock.
    pub(super) fn hour_limits(&self) -> (i32, i32) {
        if self.is_twelve_hour {
            return (1, 12);
        }
        (0, 23)
    }

    /// The value React Aria gives the segment of `kind`: an empty era
    /// stands at the last one.
    pub(super) fn limit_value(&self, kind: SegmentKind) -> Option<i32> {
        let is_era = kind == SegmentKind::Era;
        if is_era {
            let index = self.era.map(Era::index);
            return Some(index.unwrap_or(1));
        }
        self.get(kind)
    }

    /// Whether every part of `segments` is set.
    pub(super) fn is_complete(&self, segments: &[SegmentKind]) -> bool {
        segments.iter().all(|kind| self.get(*kind).is_some())
    }

    /// Whether every part of `segments` is empty.
    pub(super) fn is_cleared(&self, segments: &[SegmentKind]) -> bool {
        segments.iter().all(|kind| self.get(*kind).is_none())
    }

    /// Whether `moment` holds the parts of `segments` as the draft does,
    /// that is, nothing was brought into range (`validate`).
    pub(super) fn matches(&self, moment: Moment, segments: &[SegmentKind]) -> bool {
        segments.iter().all(|kind| self.matches_part(moment, *kind))
    }

    /// Whether `moment` holds the part of `kind` as the draft does.
    fn matches_part(&self, moment: Moment, kind: SegmentKind) -> bool {
        let is_hour_part = matches!(kind, SegmentKind::Hour | SegmentKind::DayPeriod);
        if is_hour_part {
            let (day_period, hour) = self.on_clock(moment.hour as i32);
            let is_same_period = self.day_period == day_period;
            let is_same_hour = self.hour == Some(hour);
            return is_same_period && is_same_hour;
        }
        self.get(kind) == moment.part(kind)
    }

    /// The draft with `kind` set to `value` (`set`): a new hour takes the
    /// placeholder's day period, a new year its era.
    pub(super) fn set(&self, kind: SegmentKind, value: i32, placeholder: Moment) -> Self {
        let mut next = *self;
        next.put(kind, Some(value));
        next.fill_companions(kind, placeholder);
        next
    }

    /// The day period of a new hour, the era of a new year.
    fn fill_companions(&mut self, kind: SegmentKind, placeholder: Moment) {
        let is_hour = kind == SegmentKind::Hour;
        let lacks_period = self.day_period.is_none();
        let needs_period = is_hour && lacks_period;
        if needs_period {
            let (day_period, _) = self.on_clock(placeholder.hour as i32);
            self.day_period = day_period;
        }
        let is_year = kind == SegmentKind::Year;
        let lacks_era = self.era.is_none();
        let needs_era = is_year && lacks_era;
        if needs_era {
            self.era = Some(placeholder.era);
        }
    }

    /// The draft with `kind` empty; an empty year empties the era.
    pub(super) fn clear(&self, kind: SegmentKind) -> Self {
        let mut next = *self;
        next.put(kind, None);
        let is_year = kind == SegmentKind::Year;
        if is_year {
            next.era = None;
        }
        next
    }

    /// The draft with `kind` moved by `amount` (`cycle`): an empty part
    /// takes the placeholder's instead, except the era and the day period.
    pub(super) fn cycle(&self, kind: SegmentKind, amount: i32, placeholder: Moment) -> Self {
        let current = self.get(kind);
        let starts_from_placeholder = !matches!(kind, SegmentKind::DayPeriod | SegmentKind::Era);
        let is_empty = current.is_none();
        let takes_placeholder = is_empty && starts_from_placeholder;
        if takes_placeholder {
            return self.with_placeholder(kind, placeholder);
        }
        let mut next = *self;
        let value = current.unwrap_or(0);
        match kind {
            SegmentKind::Era => {
                let index = self.era.map_or(-1, Era::index);
                let moved = cycle_value(index, amount, 0, 1, false);
                next.era = Some(Era::of_index(moved));
            }
            SegmentKind::Year => next.cycle_year(amount, placeholder),
            SegmentKind::Month => next.month = Some(cycle_value(value, amount, 1, 12, false)),
            SegmentKind::Day => next.day = Some(cycle_value(value, amount, 1, 31, false)),
            SegmentKind::Hour => {
                let (min, max) = self.hour_limits();
                next.hour = Some(cycle_value(value, amount, min, max, false));
                next.fill_companions(kind, placeholder);
            }
            SegmentKind::DayPeriod => {
                next.day_period = Some(cycle_value(value, amount, 0, 1, false));
            }
            SegmentKind::Minute => next.minute = Some(cycle_value(value, amount, 0, 59, true)),
            SegmentKind::Literal => {}
        }
        next
    }

    /// The draft with the placeholder's part of `kind`.
    fn with_placeholder(&self, kind: SegmentKind, placeholder: Moment) -> Self {
        let mut next = *self;
        let is_hour = kind == SegmentKind::Hour;
        if is_hour {
            let (day_period, hour) = self.on_clock(placeholder.hour as i32);
            next.day_period = day_period;
            next.hour = Some(hour);
            return next;
        }
        next.put(kind, placeholder.part(kind));
        let is_year = kind == SegmentKind::Year;
        let lacks_era = next.era.is_none();
        let needs_era = is_year && lacks_era;
        if needs_era {
            next.era = Some(placeholder.era);
        }
        next
    }

    /// Moves the year by `amount`, rounded to its multiples, crossing into
    /// the other era below year 1 (`CalendarDate.cycle('year')`).
    fn cycle_year(&mut self, amount: i32, placeholder: Moment) {
        let mut era = self.era.unwrap_or(placeholder.era);
        let year = self.year.unwrap_or(placeholder.year);
        let mut step = amount;
        let is_inverse = era == Era::BeforeCommonEra;
        if is_inverse {
            step = -amount;
        }
        let mut moved = cycle_year_value(year, step);
        let leaves_era = moved <= 0;
        if leaves_era {
            era = era.other();
            moved = 1 - moved;
        }
        self.era = Some(era);
        self.year = Some(moved.clamp(1, MAX_YEAR));
    }

    /// The whole value: each empty part taken from `base`, then each part
    /// brought into range (`toValue`).
    pub(super) fn to_moment(self, layout: Layout, base: Moment) -> Moment {
        let mut moment = base;
        if layout.has_date {
            moment.era = self.era.unwrap_or(base.era);
            moment.year = self.year.unwrap_or(base.year);
            moment.month = non_negative(self.month, base.month);
            moment.day = non_negative(self.day, base.day);
        }
        if layout.has_hour {
            moment.hour = self.day_hour(base) as u32;
            moment.minute = non_negative(self.minute, base.minute);
        }
        moment.constrain()
    }

    /// The hour of the day the draft stands for. On a 12-hour clock an
    /// empty hour is midnight, or noon after PM; on a 24-hour clock it is
    /// `base`'s.
    fn day_hour(&self, base: Moment) -> i32 {
        if !self.is_twelve_hour {
            let hour = non_negative(self.hour, base.hour);
            return hour as i32;
        }
        let day_period = self.day_period.unwrap_or(0);
        let Some(hour) = self.hour else {
            let is_afternoon = day_period == 1;
            if is_afternoon {
                return 12;
            }
            return 0;
        };
        from_twelve_hour(hour, day_period).max(0)
    }
}

/// `part` when set, else `base`, kept at zero or above.
fn non_negative(part: Option<i32>, base: u32) -> u32 {
    let Some(part) = part else {
        return base;
    };
    part.max(0) as u32
}

/// `hour` of a day on a 12-hour clock: its day period (0 for AM) and its
/// hour from 1 to 12 (`toHourCycle` for `h12`).
pub(super) fn to_twelve_hour(hour: i32) -> (i32, i32) {
    let is_afternoon = hour >= 12;
    let mut day_period = 0;
    if is_afternoon {
        day_period = 1;
    }
    let mut shown = hour;
    let is_midnight = hour == 0;
    let is_after_noon = hour > 12;
    if is_midnight {
        shown = 12;
    }
    if is_after_noon {
        shown = hour - 12;
    }
    (day_period, shown)
}

/// The hour of the day of `hour` on a 12-hour clock (`fromHourCycle`).
fn from_twelve_hour(hour: i32, day_period: i32) -> i32 {
    let mut day_hour = hour;
    let is_twelve = hour == 12;
    if is_twelve {
        day_hour = 0;
    }
    let is_afternoon = day_period == 1;
    if is_afternoon {
        day_hour += 12;
    }
    day_hour
}

/// `value` moved by `amount` between `min` and `max`: past one end it comes
/// in from the other, and `round` lands on multiples of `amount`
/// (`cycleValue`).
fn cycle_value(value: i32, amount: i32, min: i32, max: i32, round: bool) -> i32 {
    if !round {
        return cycle_plain(value, amount, min, max);
    }
    let mut moved = value + amount.signum();
    let is_below = moved < min;
    if is_below {
        moved = max;
    }
    moved = round_to_step(moved, amount);
    let is_above = moved > max;
    if is_above {
        moved = min;
    }
    moved
}

/// `value` moved by `amount`, wrapping between `min` and `max`.
fn cycle_plain(value: i32, amount: i32, min: i32, max: i32) -> i32 {
    let moved = value + amount;
    let is_below = moved < min;
    if is_below {
        return max - (min - moved - 1);
    }
    let is_above = moved > max;
    if is_above {
        return min + (moved - max - 1);
    }
    moved
}

/// `value` rounded up to a multiple of `amount` when it grows, down when
/// it shrinks.
fn round_to_step(value: i32, amount: i32) -> i32 {
    let step = amount.abs().max(1);
    let is_growing = amount > 0;
    if is_growing {
        let floored = (-value).div_euclid(step);
        return -floored * step;
    }
    value.div_euclid(step) * step
}

/// The year moved by `amount` as `CalendarDate.cycle` moves it: no lower
/// end, and past 9999 back to 1.
fn cycle_year_value(year: i32, amount: i32) -> i32 {
    let moved = year + amount.signum();
    let rounded = round_to_step(moved, amount);
    let is_above = rounded > MAX_YEAR;
    if is_above {
        return 1;
    }
    rounded
}
