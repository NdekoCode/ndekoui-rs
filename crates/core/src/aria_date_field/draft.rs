use super::{FieldValue, MAX_YEAR, SegmentKind, TimeValue};
use crate::date::{CalendarDate, days_in_month};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Layout {
    pub(super) has_date: bool,
    pub(super) has_hour: bool,
    pub(super) has_minute: bool,
    pub(super) is_twelve_hour: bool,
}

impl Layout {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Era {
    BeforeCommonEra,
    CommonEra,
}

impl Era {
    pub(super) fn index(self) -> i32 {
        match self {
            Self::BeforeCommonEra => 0,
            Self::CommonEra => 1,
        }
    }

    fn of_index(index: i32) -> Self {
        let is_first = index <= 0;
        if is_first {
            return Self::BeforeCommonEra;
        }
        Self::CommonEra
    }

    pub(super) fn short_name(self) -> &'static str {
        match self {
            Self::BeforeCommonEra => "BC",
            Self::CommonEra => "AD",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::BeforeCommonEra => Self::CommonEra,
            Self::CommonEra => Self::BeforeCommonEra,
        }
    }
}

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

    pub(super) fn of_value(value: FieldValue, today: CalendarDate) -> Self {
        match value {
            FieldValue::Date(date) => Self::midnight(date),
            FieldValue::Time(time) => Self::midnight(today).at(time),
            FieldValue::DateTime(date, time) => Self::midnight(date).at(time),
        }
    }

    fn at(mut self, time: TimeValue) -> Self {
        self.hour = time.hour();
        self.minute = time.minute();
        self
    }

    fn extended_year(self) -> i32 {
        match self.era {
            Era::BeforeCommonEra => 1 - self.year,
            Era::CommonEra => self.year,
        }
    }

    pub(super) fn date(self) -> CalendarDate {
        let year = self.extended_year();
        let day = CalendarDate::new(year, self.month, self.day);
        day.unwrap_or_else(|| CalendarDate::from_days_since_epoch(0))
    }

    pub(super) fn era(self) -> Era {
        self.era
    }

    pub(super) fn hour(self) -> u32 {
        self.hour
    }

    pub(super) fn minute(self) -> u32 {
        self.minute
    }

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Draft {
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
    pub(super) fn empty(layout: Layout) -> Self {
        Self {
            is_twelve_hour: layout.is_twelve_hour,
            ..Self::default()
        }
    }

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

    pub(super) fn on_clock(&self, hour: i32) -> (Option<i32>, i32) {
        if !self.is_twelve_hour {
            return (None, hour);
        }
        let (day_period, shown) = to_twelve_hour(hour);
        (Some(day_period), shown)
    }

    pub(super) fn era(&self) -> Option<Era> {
        self.era
    }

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

    pub(super) fn hour_limits(&self) -> (i32, i32) {
        if self.is_twelve_hour {
            return (1, 12);
        }
        (0, 23)
    }

    pub(super) fn limit_value(&self, kind: SegmentKind) -> Option<i32> {
        let is_era = kind == SegmentKind::Era;
        if is_era {
            let index = self.era.map(Era::index);
            return Some(index.unwrap_or(1));
        }
        self.get(kind)
    }

    pub(super) fn is_complete(&self, segments: &[SegmentKind]) -> bool {
        segments.iter().all(|kind| self.get(*kind).is_some())
    }

    pub(super) fn is_cleared(&self, segments: &[SegmentKind]) -> bool {
        segments.iter().all(|kind| self.get(*kind).is_none())
    }

    pub(super) fn matches(&self, moment: Moment, segments: &[SegmentKind]) -> bool {
        segments.iter().all(|kind| self.matches_part(moment, *kind))
    }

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

    pub(super) fn set(&self, kind: SegmentKind, value: i32, placeholder: Moment) -> Self {
        let mut next = *self;
        next.put(kind, Some(value));
        next.fill_companions(kind, placeholder);
        next
    }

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

    pub(super) fn clear(&self, kind: SegmentKind) -> Self {
        let mut next = *self;
        next.put(kind, None);
        let is_year = kind == SegmentKind::Year;
        if is_year {
            next.era = None;
        }
        next
    }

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

fn non_negative(part: Option<i32>, base: u32) -> u32 {
    let Some(part) = part else {
        return base;
    };
    part.max(0) as u32
}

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

fn round_to_step(value: i32, amount: i32) -> i32 {
    let step = amount.abs().max(1);
    let is_growing = amount > 0;
    if is_growing {
        let floored = (-value).div_euclid(step);
        return -floored * step;
    }
    value.div_euclid(step) * step
}

fn cycle_year_value(year: i32, amount: i32) -> i32 {
    let moved = year + amount.signum();
    let rounded = round_to_step(moved, amount);
    let is_above = rounded > MAX_YEAR;
    if is_above {
        return 1;
    }
    rounded
}
