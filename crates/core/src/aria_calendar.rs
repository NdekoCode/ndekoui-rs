mod cells;
mod labels;

pub use cells::{CalendarCells, CalendarValue, CellState};
pub use labels::{
    LABEL_FIRST_AVAILABLE_DATE, LABEL_LAST_AVAILABLE_DATE, LABEL_NEXT, LABEL_PREVIOUS,
    PROMPT_FINISH_RANGE, PROMPT_START_RANGE, calendar_label, selected_date_description,
};

use crate::date::{CalendarDate, WeekdayIndex};
use crate::date_format::narrow_weekday_name;

pub const SUNDAY: WeekdayIndex = 0;

const WEEK_LENGTH: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CalendarRange {
    pub start: CalendarDate,
    pub end: CalendarDate,
}

impl CalendarRange {
    pub fn between(first: CalendarDate, second: CalendarDate) -> Self {
        let start = first.min(second);
        let end = first.max(second);
        Self { start, end }
    }

    pub fn contains(self, date: CalendarDate) -> bool {
        let is_after_start = date >= self.start;
        let is_before_end = date <= self.end;
        is_after_start && is_before_end
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AriaCalendarOptions {
    pub today: CalendarDate,
    pub min: Option<CalendarDate>,
    pub max: Option<CalendarDate>,
    pub is_disabled: bool,
    pub is_read_only: bool,
    pub is_invalid: bool,
    pub first_day_of_week: Option<WeekdayIndex>,
}

impl AriaCalendarOptions {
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

    pub fn week_start(&self) -> WeekdayIndex {
        self.first_day_of_week.unwrap_or(SUNDAY)
    }

    pub fn is_out_of_bounds(&self, date: CalendarDate) -> bool {
        let is_before_min = self.min.is_some_and(|min| date < min);
        let is_after_max = self.max.is_some_and(|max| date > max);
        is_before_min || is_after_max
    }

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

    fn month_start_of(&self, date: CalendarDate) -> CalendarDate {
        let aligned = date.start_of_month();
        self.constrain_start(date, aligned)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarView {
    pub focused_date: CalendarDate,
    pub start: CalendarDate,
}

impl CalendarView {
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

    pub fn end(self) -> CalendarDate {
        self.start.end_of_month()
    }

    pub fn contains(self, date: CalendarDate) -> bool {
        let is_after_start = date >= self.start;
        let is_before_end = date <= self.end();
        is_after_start && is_before_end
    }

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

    fn with_focus(self, focused_date: CalendarDate) -> Self {
        Self {
            focused_date,
            start: self.start,
        }
    }

    pub fn focus_cell(self, date: CalendarDate, options: &AriaCalendarOptions) -> Self {
        let focused_date = options.constrain(date);
        let moved = self.with_focus(focused_date);
        moved.settled(options)
    }

    pub fn next_page(self, options: &AriaCalendarOptions) -> Self {
        self.turn_page(1, options)
    }

    pub fn previous_page(self, options: &AriaCalendarOptions) -> Self {
        self.turn_page(-1, options)
    }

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

    pub fn is_previous_page_invalid(self, options: &AriaCalendarOptions) -> bool {
        let day_before = self.start.add_days(-1);
        options.is_out_of_bounds(day_before)
    }

    pub fn is_next_page_invalid(self, options: &AriaCalendarOptions) -> bool {
        let day_after = self.end().add_days(1);
        options.is_out_of_bounds(day_after)
    }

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

    pub fn title(self) -> String {
        crate::date_format::month_and_year(self.start)
    }
}

fn week_from(first: CalendarDate) -> [CalendarDate; 7] {
    let mut days = [first; 7];
    for (offset, day) in days.iter_mut().enumerate() {
        *day = first.add_days(offset as i64);
    }
    days
}

pub fn weekday_headers(options: &AriaCalendarOptions) -> [&'static str; 7] {
    let first = options.week_start();
    let mut names = [""; 7];
    for (offset, name) in names.iter_mut().enumerate() {
        let weekday = first + offset as u32;
        *name = narrow_weekday_name(weekday % WEEK_LENGTH);
    }
    names
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusStep {
    NextDay,
    PreviousDay,
    NextWeek,
    PreviousWeek,
    NextMonth,
    PreviousMonth,
    NextYear,
    PreviousYear,
    MonthStart,
    MonthEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarKey {
    Move(FocusStep),
    Select,
    Cancel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
}

impl KeyModifiers {
    fn is_none(self) -> bool {
        self == Self::default()
    }

    fn is_shift_only(self) -> bool {
        let shift_only = Self {
            shift: true,
            ..Self::default()
        };
        self == shift_only
    }
}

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

fn day_steps(is_rtl: bool) -> (FocusStep, FocusStep) {
    if is_rtl {
        return (FocusStep::PreviousDay, FocusStep::NextDay);
    }
    (FocusStep::NextDay, FocusStep::PreviousDay)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeAnchor {
    pub date: Option<CalendarDate>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeChoice {
    Anchored(CalendarDate),
    Chosen(CalendarRange),
}

impl RangeAnchor {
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

fn is_within_reach(date: CalendarDate, limit: CalendarDate, direction: i64) -> bool {
    if direction < 0 {
        return date >= limit;
    }
    date <= limit
}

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
