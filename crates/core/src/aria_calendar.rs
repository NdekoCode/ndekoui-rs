//! React Aria's `Calendar` and `RangeCalendar` without the page, for a
//! calendar that shows one month in `en-US`: the month on show and the
//! focused day ([`CalendarView`]), the key map ([`calendar_key`]), a range's
//! anchor and the days it may reach ([`RangeAnchor`]), each cell's state
//! and label ([`CalendarCells`]) and the calendar's other labels.
//!
//! The flavours keep the state (the view, whether the grid holds the
//! focus, the value and a range's anchor) and ask these functions what it
//! becomes and what each part shows.
//!
//! Ported from `react-stately` 3.51.0 (`useCalendarState`,
//! `useRangeCalendarState`) and `react-aria` 3.53.1 (`useCalendarBase`,
//! `useCalendarGrid`, `useCalendarCell`), Apache License 2.0, Copyright 2019
//! Adobe. THIRD_PARTY_NOTICES.md holds the notice.

mod cells;
mod labels;

pub use cells::{CalendarCells, CalendarValue, CellState};
pub use labels::{
    LABEL_FIRST_AVAILABLE_DATE, LABEL_LAST_AVAILABLE_DATE, LABEL_NEXT, LABEL_PREVIOUS,
    PROMPT_FINISH_RANGE, PROMPT_START_RANGE, calendar_label, selected_date_description,
};

use crate::date::{CalendarDate, WeekdayIndex};
use crate::date_format::narrow_weekday_name;

/// Sunday, where `en-US` weeks start.
pub const SUNDAY: WeekdayIndex = 0;

/// Days in a week.
const WEEK_LENGTH: u32 = 7;

/// A range of days, its start never after its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CalendarRange {
    /// The first day.
    pub start: CalendarDate,
    /// The last day.
    pub end: CalendarDate,
}

impl CalendarRange {
    /// The range between two days, in either order (`makeRange`).
    pub fn between(first: CalendarDate, second: CalendarDate) -> Self {
        let start = first.min(second);
        let end = first.max(second);
        Self { start, end }
    }

    /// Whether `date` lies within the range, its ends included.
    pub fn contains(self, date: CalendarDate) -> bool {
        let is_after_start = date >= self.start;
        let is_before_end = date <= self.end;
        is_after_start && is_before_end
    }
}

/// What a calendar knows besides its state: the page's today and the
/// calendar's props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AriaCalendarOptions {
    /// Today in the page's time zone.
    pub today: CalendarDate,
    /// The first day that may be focused or chosen (`minValue`).
    pub min: Option<CalendarDate>,
    /// The last day that may be focused or chosen (`maxValue`).
    pub max: Option<CalendarDate>,
    /// Nothing can be focused or chosen (`isDisabled`).
    pub is_disabled: bool,
    /// Days can be focused but not chosen (`isReadOnly`).
    pub is_read_only: bool,
    /// The value shows as invalid (`isInvalid`).
    pub is_invalid: bool,
    /// The weekday weeks start on (`firstDayOfWeek`); Sunday when none, as
    /// in `en-US`.
    pub first_day_of_week: Option<WeekdayIndex>,
}

impl AriaCalendarOptions {
    /// A calendar with no limits, on the page whose today is `today`.
    pub fn new(today: CalendarDate) -> Self {
        Self {
            today,
            min: None,
            max: None,
            is_disabled: false,
            is_read_only: false,
            is_invalid: false,
            first_day_of_week: None,
        }
    }

    /// The weekday weeks start on.
    pub fn week_start(&self) -> WeekdayIndex {
        self.first_day_of_week.unwrap_or(SUNDAY)
    }

    /// Whether `date` lies before `min` or after `max` (`isInvalid`).
    pub fn is_out_of_bounds(&self, date: CalendarDate) -> bool {
        let is_before_min = self.min.is_some_and(|min| date < min);
        let is_after_max = self.max.is_some_and(|max| date > max);
        is_before_min || is_after_max
    }

    /// `date` kept between `min` and `max` (`constrainValue`).
    pub fn constrain(&self, date: CalendarDate) -> CalendarDate {
        let mut kept = date;
        if let Some(min) = self.min {
            kept = kept.max(min);
        }
        if let Some(max) = self.max {
            kept = kept.min(max);
        }
        kept
    }

    /// The first day of the month to show from `aligned`, kept between the
    /// months of `min` and `max` while `date` lies within them
    /// (`constrainStart` for a one-month view).
    fn constrain_start(&self, date: CalendarDate, aligned: CalendarDate) -> CalendarDate {
        let mut start = aligned;
        if let Some(min) = self.min {
            let is_after_min = date >= min;
            if is_after_min {
                start = start.max(min.start_of_month());
            }
        }
        if let Some(max) = self.max {
            let is_before_max = date <= max;
            if is_before_max {
                start = start.min(max.start_of_month());
            }
        }
        start
    }

    /// The first day of the month that shows `date` (`alignStart`, and
    /// `alignCenter` and `alignEnd`, which agree for one month).
    fn month_start_of(&self, date: CalendarDate) -> CalendarDate {
        let aligned = date.start_of_month();
        self.constrain_start(date, aligned)
    }
}

/// The month on show and the day that holds the focus, or takes it when
/// the grid gets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarView {
    /// The focused day.
    pub focused_date: CalendarDate,
    /// The first day of the month on show.
    pub start: CalendarDate,
}

impl CalendarView {
    /// The view a calendar opens on: the default focused day, else the
    /// value, else today, kept within the limits.
    pub fn opening(
        default_focused: Option<CalendarDate>,
        value: Option<CalendarDate>,
        options: &AriaCalendarOptions,
    ) -> Self {
        let wanted = default_focused.or(value);
        let wanted = wanted.unwrap_or(options.today);
        let focused_date = options.constrain(wanted);
        let start = options.month_start_of(focused_date);
        Self {
            focused_date,
            start,
        }
    }

    /// The last day of the month on show.
    pub fn end(self) -> CalendarDate {
        self.start.end_of_month()
    }

    /// Whether `date` lies in the month on show.
    pub fn contains(self, date: CalendarDate) -> bool {
        let is_after_start = date >= self.start;
        let is_before_end = date <= self.end();
        is_after_start && is_before_end
    }

    /// The view with the focus kept within the limits and the month turned
    /// to show the focused day, as the state settles after each change.
    pub fn settled(self, options: &AriaCalendarOptions) -> Self {
        let focused_date = options.constrain(self.focused_date);
        let mut start = self.start;
        let is_shown = self.contains(focused_date);
        if !is_shown {
            start = options.month_start_of(focused_date);
        }
        Self {
            focused_date,
            start,
        }
    }

    /// The view with `focused_date` and the same month.
    fn with_focus(self, focused_date: CalendarDate) -> Self {
        Self {
            focused_date,
            start: self.start,
        }
    }

    /// The focus moved to `date` (`focusCell`).
    pub fn focus_cell(self, date: CalendarDate, options: &AriaCalendarOptions) -> Self {
        let focused_date = options.constrain(date);
        let moved = self.with_focus(focused_date);
        moved.settled(options)
    }

    /// The next month, the focus moving by a month (`focusNextPage`).
    pub fn next_page(self, options: &AriaCalendarOptions) -> Self {
        self.turn_page(1, options)
    }

    /// The previous month, the focus moving by a month
    /// (`focusPreviousPage`).
    pub fn previous_page(self, options: &AriaCalendarOptions) -> Self {
        self.turn_page(-1, options)
    }

    /// The month `months` away, the focus moving with it.
    fn turn_page(self, months: i32, options: &AriaCalendarOptions) -> Self {
        let aligned = self.start.add_months(months);
        let moved_focus = self.focused_date.add_months(months);
        let focused_date = options.constrain(moved_focus);
        let start = options.constrain_start(self.focused_date, aligned);
        let start = start.start_of_month();
        let turned = Self {
            focused_date,
            start,
        };
        turned.settled(options)
    }

    /// Whether the month before cannot be shown, which disables the
    /// previous button.
    pub fn is_previous_page_invalid(self, options: &AriaCalendarOptions) -> bool {
        let day_before = self.start.add_days(-1);
        options.is_out_of_bounds(day_before)
    }

    /// Whether the month after cannot be shown, which disables the next
    /// button.
    pub fn is_next_page_invalid(self, options: &AriaCalendarOptions) -> bool {
        let day_after = self.end().add_days(1);
        options.is_out_of_bounds(day_after)
    }

    /// The view after a key of the grid moved the focus.
    pub fn step(self, step: FocusStep, options: &AriaCalendarOptions) -> Self {
        let focused = self.focused_date;
        let target = match step {
            FocusStep::NextDay => focused.add_days(1),
            FocusStep::PreviousDay => focused.add_days(-1),
            FocusStep::NextWeek => focused.add_weeks(1),
            FocusStep::PreviousWeek => focused.add_weeks(-1),
            FocusStep::NextMonth => focused.add_months(1),
            FocusStep::PreviousMonth => focused.add_months(-1),
            FocusStep::NextYear => focused.add_years(1),
            FocusStep::PreviousYear => focused.add_years(-1),
            FocusStep::MonthStart => focused.start_of_month(),
            FocusStep::MonthEnd => focused.end_of_month(),
        };
        self.focus_cell(target, options)
    }

    /// The month's weeks, each its seven days from the week's first day
    /// (`getWeeksInMonth` and `getDatesInWeek`).
    pub fn weeks(self, options: &AriaCalendarOptions) -> Vec<[CalendarDate; 7]> {
        let week_start = options.week_start();
        let first_week_day = self.start.start_of_week(week_start);
        let lead = self.start.days_since(first_week_day);
        let days_in_month = self.end().day() as i64;
        let covered = lead + days_in_month;
        let week_length = WEEK_LENGTH as i64;
        let week_count = (covered + week_length - 1) / week_length;
        (0..week_count)
            .map(|index| week_from(first_week_day.add_weeks(index)))
            .collect()
    }

    /// The month and year on show, the heading and the end of the
    /// calendar's label: `November 2026`.
    pub fn title(self) -> String {
        crate::date_format::month_and_year(self.start)
    }
}

/// The seven days from `first`.
fn week_from(first: CalendarDate) -> [CalendarDate; 7] {
    let mut days = [first; 7];
    for (offset, day) in days.iter_mut().enumerate() {
        *day = first.add_days(offset as i64);
    }
    days
}

/// The weekday headers, narrow, from the first day of the week:
/// `S M T W T F S` for `en-US`.
pub fn weekday_headers(options: &AriaCalendarOptions) -> [&'static str; 7] {
    let first = options.week_start();
    let mut names = [""; 7];
    for (offset, name) in names.iter_mut().enumerate() {
        let weekday = first + offset as u32;
        *name = narrow_weekday_name(weekday % WEEK_LENGTH);
    }
    names
}

/// Where a key of the grid moves the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusStep {
    /// A day later.
    NextDay,
    /// A day earlier.
    PreviousDay,
    /// A week later.
    NextWeek,
    /// A week earlier.
    PreviousWeek,
    /// A month later.
    NextMonth,
    /// A month earlier.
    PreviousMonth,
    /// A year later.
    NextYear,
    /// A year earlier.
    PreviousYear,
    /// The first day of the focused day's month.
    MonthStart,
    /// The last day of the focused day's month.
    MonthEnd,
}

/// What a key pressed on the grid does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarKey {
    /// Moves the focus.
    Move(FocusStep),
    /// Chooses the focused day (`selectFocusedDate`).
    Select,
    /// Drops a range's anchor; the key goes on to the page.
    Cancel,
}

/// The modifier keys held with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    /// Shift.
    pub shift: bool,
    /// Alt or Option.
    pub alt: bool,
    /// Control.
    pub ctrl: bool,
    /// Meta or Command.
    pub meta: bool,
}

impl KeyModifiers {
    /// Whether no modifier is held.
    fn is_none(self) -> bool {
        self == Self::default()
    }

    /// Whether Shift alone is held.
    fn is_shift_only(self) -> bool {
        let shift_only = Self {
            shift: true,
            ..Self::default()
        };
        self == shift_only
    }
}

/// What `key` does on the grid, matched with its modifiers exactly as
/// React Aria's shortcuts are: Shift goes with Page Up and Page Down only.
/// A repeated key does nothing for Home, End and Escape. Arrows swap in a
/// right-to-left calendar.
pub fn calendar_key(
    key: &str,
    modifiers: KeyModifiers,
    is_repeat: bool,
    is_rtl: bool,
) -> Option<CalendarKey> {
    if modifiers.is_shift_only() {
        return match key {
            "PageUp" => Some(CalendarKey::Move(FocusStep::PreviousYear)),
            "PageDown" => Some(CalendarKey::Move(FocusStep::NextYear)),
            _ => None,
        };
    }
    if !modifiers.is_none() {
        return None;
    }
    let (forward, backward) = day_steps(is_rtl);
    let repeating = match key {
        "Enter" | " " => Some(CalendarKey::Select),
        "PageUp" => Some(CalendarKey::Move(FocusStep::PreviousMonth)),
        "PageDown" => Some(CalendarKey::Move(FocusStep::NextMonth)),
        "ArrowLeft" => Some(CalendarKey::Move(backward)),
        "ArrowRight" => Some(CalendarKey::Move(forward)),
        "ArrowUp" => Some(CalendarKey::Move(FocusStep::PreviousWeek)),
        "ArrowDown" => Some(CalendarKey::Move(FocusStep::NextWeek)),
        _ => None,
    };
    if repeating.is_some() {
        return repeating;
    }
    if is_repeat {
        return None;
    }
    match key {
        "Home" => Some(CalendarKey::Move(FocusStep::MonthStart)),
        "End" => Some(CalendarKey::Move(FocusStep::MonthEnd)),
        "Escape" => Some(CalendarKey::Cancel),
        _ => None,
    }
}

/// The steps of the arrow keys that point forward and backward in reading
/// order: a day later and a day earlier, swapped right to left.
fn day_steps(is_rtl: bool) -> (FocusStep, FocusStep) {
    if is_rtl {
        return (FocusStep::PreviousDay, FocusStep::NextDay);
    }
    (FocusStep::NextDay, FocusStep::PreviousDay)
}

/// A range calendar's anchor: the day a new range starts from while the
/// other end is being picked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeAnchor {
    /// The day the new range starts from.
    pub date: Option<CalendarDate>,
}

/// What choosing a day did to a range calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeChoice {
    /// The day became the anchor.
    Anchored(CalendarDate),
    /// The range between the anchor and the day was chosen.
    Chosen(CalendarRange),
}

impl RangeAnchor {
    /// The range shown: from the anchor to the focused day while picking,
    /// else the value (`highlightedRange`).
    pub fn highlighted(
        self,
        focused: CalendarDate,
        value: Option<CalendarRange>,
    ) -> Option<CalendarRange> {
        match self.date {
            Some(anchor) => Some(CalendarRange::between(anchor, focused)),
            None => value,
        }
    }

    /// The limits while picking: no further than the first unavailable day
    /// on each side of the anchor, looked for within a month
    /// (`availableRange`).
    pub fn bounded(
        self,
        options: &AriaCalendarOptions,
        is_unavailable: &dyn Fn(CalendarDate) -> bool,
    ) -> AriaCalendarOptions {
        let mut bounded = *options;
        let Some(anchor) = self.date else {
            return bounded;
        };
        let reach_start = available_end(anchor, -1, is_unavailable);
        let reach_end = available_end(anchor, 1, is_unavailable);
        if let Some(start) = reach_start {
            let kept = options.min.map_or(start, |min| min.max(start));
            bounded.min = Some(kept);
        }
        if let Some(end) = reach_end {
            let kept = options.max.map_or(end, |max| max.min(end));
            bounded.max = Some(kept);
        }
        bounded
    }

    /// Chooses `date` (`selectDate`): the first choice anchors, the second
    /// chooses the range. `options` are the bounded limits. Nothing happens
    /// in a read-only calendar, or when no available day lies between the
    /// month's first day and `date`.
    pub fn choose(
        self,
        date: CalendarDate,
        view: CalendarView,
        options: &AriaCalendarOptions,
        is_unavailable: &dyn Fn(CalendarDate) -> bool,
    ) -> Option<RangeChoice> {
        if options.is_read_only {
            return None;
        }
        let constrained = options.constrain(date);
        let available = previous_available_date(constrained, view.start, is_unavailable)?;
        let choice = match self.date {
            None => RangeChoice::Anchored(available),
            Some(anchor) => RangeChoice::Chosen(CalendarRange::between(anchor, available)),
        };
        Some(choice)
    }
}

/// The last available day from `anchor` going `direction` (1 or -1) before
/// an unavailable one, looked for within a month; none when every day of
/// that month is available (`nextUnavailableDate`).
fn available_end(
    anchor: CalendarDate,
    direction: i64,
    is_unavailable: &dyn Fn(CalendarDate) -> bool,
) -> Option<CalendarDate> {
    let months = direction as i32;
    let limit = anchor.add_months(months);
    let mut next = anchor.add_days(direction);
    loop {
        let is_within = is_within_reach(next, limit, direction);
        if !is_within {
            break;
        }
        if is_unavailable(next) {
            break;
        }
        next = next.add_days(direction);
    }
    let found_unavailable = is_unavailable(next);
    if !found_unavailable {
        return None;
    }
    let last_available = next.add_days(-direction);
    Some(last_available)
}

/// Whether `date` has not gone past `limit` going `direction`.
fn is_within_reach(date: CalendarDate, limit: CalendarDate, direction: i64) -> bool {
    if direction < 0 {
        return date >= limit;
    }
    date <= limit
}

/// `date`, or the last available day before it, no earlier than `floor`
/// (`previousAvailableDate`).
pub fn previous_available_date(
    date: CalendarDate,
    floor: CalendarDate,
    is_unavailable: &dyn Fn(CalendarDate) -> bool,
) -> Option<CalendarDate> {
    let mut candidate = date;
    while candidate >= floor && is_unavailable(candidate) {
        candidate = candidate.add_days(-1);
    }
    let is_above_floor = candidate >= floor;
    if !is_above_floor {
        return None;
    }
    Some(candidate)
}

/// The day the focus goes to after the keyboard anchored a range at
/// `anchor`: the day after, else the day before, when it may be focused
/// (`focusNearestAvailableDate`). `options` are the limits bounded by that
/// anchor.
pub fn nearest_available_date(
    anchor: CalendarDate,
    options: &AriaCalendarOptions,
) -> Option<CalendarDate> {
    let mut next = anchor.add_days(1);
    let is_after_invalid = options.is_out_of_bounds(next);
    if is_after_invalid {
        next = anchor.add_days(-1);
    }
    let is_next_invalid = options.is_out_of_bounds(next);
    if is_next_invalid {
        return None;
    }
    Some(next)
}

/// A single calendar's choice of `date` (`selectDate` and `setValue`):
/// `date` kept within the limits, or the last available day before it,
/// none in a disabled or read-only calendar or when no day is available.
pub fn single_choice(
    date: CalendarDate,
    view: CalendarView,
    options: &AriaCalendarOptions,
    is_unavailable: &dyn Fn(CalendarDate) -> bool,
) -> Option<CalendarDate> {
    let is_locked = options.is_disabled || options.is_read_only;
    if is_locked {
        return None;
    }
    let constrained = options.constrain(date);
    let floor = options.min.unwrap_or_else(|| constrained.min(view.start));
    previous_available_date(constrained, floor, is_unavailable)
}
