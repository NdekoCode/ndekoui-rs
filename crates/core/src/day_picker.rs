//! react-day-picker 9.14.0 without a DOM, as ndekoui's `Calendar` uses it:
//! the months a picker shows and the days of their weeks, what each day is
//! (outside its month, disabled, hidden, today, selected, an end of the
//! range), how a click changes the selection in each mode, which day takes
//! the focus, how the arrow keys, Page Up, Page Down, Home and End move it,
//! and the English labels of the `en-US` locale react-day-picker defaults
//! to. The flavours' `DayPicker` parts draw what this module computes.
//!
//! Ported from `react-day-picker` 9.14.0, MIT License, Copyright (c)
//! 2014-2025 Giampaolo Bellavite and contributors. THIRD_PARTY_NOTICES.md
//! holds the full notice.
//!
//! ```
//! use ndekoui_core::date::CalendarDate;
//! use ndekoui_core::day_picker::{DayPickerOptions, calendar_months};
//!
//! let today = CalendarDate::new(2026, 11, 20).unwrap();
//! let options = DayPickerOptions::new(today);
//! let months = calendar_months(today.start_of_month(), &options);
//! assert_eq!(months[0].weeks.len(), 5);
//! ```

mod class_names;
mod labels;
mod selection;

use std::fmt;
use std::sync::Arc;

use crate::date::{CalendarDate, WeekdayIndex};

pub use self::class_names::{DayPickerClassNames, DayPickerPart};
pub use self::labels::{
    LABEL_MONTH_DROPDOWN, LABEL_NAV, LABEL_NEXT, LABEL_PREVIOUS, LABEL_WEEK_NUMBER_HEADER,
    LABEL_YEAR_DROPDOWN, LOCALE_CODE, format_caption, format_day, format_long_date,
    format_month_dropdown, format_week_number, format_weekday_name, format_year_dropdown,
    label_day_button, label_grid, label_gridcell, label_week_number, label_weekday,
};
pub use self::selection::{DateRange, DaySelection, add_to_range, range_includes_date};

/// The first day of the week in `en-US`: Sunday.
pub const SUNDAY: WeekdayIndex = 0;
const DAYS_PER_WEEK: usize = 7;
/// The days a month shows with `fixed_weeks`: six weeks.
const FIXED_WEEK_DAYS: usize = 42;
/// How many days the focus may skip over disabled or hidden ones.
const MOST_FOCUS_ATTEMPTS: u32 = 365;
/// The first week of a year is the one holding 1 January, in `en-US`.
const FIRST_WEEK_CONTAINS_DATE: u32 = 1;
/// How many years back a year dropdown reaches without `start_month`.
const DROPDOWN_YEARS_BACK: i32 = 100;
/// The months after January in a year.
const MONTHS_AFTER_JANUARY: i32 = 11;
/// The style of the caption a dropdown caption keeps for screen readers,
/// as react-day-picker writes it on the server.
pub const CAPTION_STATUS_STYLE: &str = "border:0;clip:rect(0 0 0 0);height:1px;margin:-1px;overflow:hidden;padding:0;position:absolute;width:1px;white-space:nowrap;word-wrap:normal";

/// How a picker chooses days, as `mode` sets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayPickerMode {
    /// `single`: one day.
    Single,
    /// `multiple`: any number of days.
    Multiple,
    /// `range`: a span of days.
    Range,
}

impl DayPickerMode {
    /// The value react-day-picker writes in `data-mode`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multiple",
            Self::Range => "range",
        }
    }

    /// Whether the grid takes several days, as `aria-multiselectable` says.
    pub fn is_multiselectable(self) -> bool {
        matches!(self, Self::Multiple | Self::Range)
    }
}

/// A test on a day, as react-day-picker's `Matcher`: `disabled`, `hidden`
/// and custom modifiers take a list of them, and a day matches when any of
/// them matches.
#[derive(Clone)]
pub enum Matcher {
    /// `true` matches every day, `false` none.
    Always(bool),
    /// That day.
    Date(CalendarDate),
    /// Any of these days.
    Dates(Vec<CalendarDate>),
    /// The days of the range, both ends included.
    Range(DateRange),
    /// The days that fall on these days of the week.
    DaysOfWeek(Vec<WeekdayIndex>),
    /// `{ before, after }`: between them when `before` comes later, else
    /// outside them.
    Interval {
        /// The day the interval ends before.
        before: CalendarDate,
        /// The day the interval starts after.
        after: CalendarDate,
    },
    /// The days after this one.
    After(CalendarDate),
    /// The days before this one.
    Before(CalendarDate),
    /// The days the function accepts.
    Test(Arc<dyn Fn(CalendarDate) -> bool + Send + Sync>),
}

impl Matcher {
    /// A matcher for the days `test` accepts.
    pub fn test(test: impl Fn(CalendarDate) -> bool + Send + Sync + 'static) -> Self {
        Self::Test(Arc::new(test))
    }

    /// Whether `date` matches, as react-day-picker's `dateMatchModifiers`
    /// tests one matcher.
    pub fn matches(&self, date: CalendarDate) -> bool {
        match self {
            Self::Always(answer) => *answer,
            Self::Date(day) => *day == date,
            Self::Dates(days) => days.contains(&date),
            Self::Range(range) => range_includes_date(range, date, false),
            Self::DaysOfWeek(weekdays) => {
                let weekday = date.weekday();
                weekdays.contains(&weekday)
            }
            Self::Interval { before, after } => interval_matches(*before, *after, date),
            Self::After(after) => date > *after,
            Self::Before(before) => date < *before,
            Self::Test(test) => test(date),
        }
    }
}

fn interval_matches(before: CalendarDate, after: CalendarDate, date: CalendarDate) -> bool {
    let is_day_before = date < before;
    let is_day_after = date > after;
    let is_closed = before > after;
    if is_closed {
        return is_day_after && is_day_before;
    }
    is_day_before || is_day_after
}

impl PartialEq for Matcher {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Always(first), Self::Always(second)) => first == second,
            (Self::Date(first), Self::Date(second)) => first == second,
            (Self::Dates(first), Self::Dates(second)) => first == second,
            (Self::Range(first), Self::Range(second)) => first == second,
            (Self::DaysOfWeek(first), Self::DaysOfWeek(second)) => first == second,
            (
                Self::Interval {
                    before: first_before,
                    after: first_after,
                },
                Self::Interval {
                    before: second_before,
                    after: second_after,
                },
            ) => first_before == second_before && first_after == second_after,
            (Self::After(first), Self::After(second)) => first == second,
            (Self::Before(first), Self::Before(second)) => first == second,
            (Self::Test(first), Self::Test(second)) => Arc::ptr_eq(first, second),
            _ => false,
        }
    }
}

impl fmt::Debug for Matcher {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Always(answer) => formatter.debug_tuple("Always").field(answer).finish(),
            Self::Date(day) => formatter.debug_tuple("Date").field(day).finish(),
            Self::Dates(days) => formatter.debug_tuple("Dates").field(days).finish(),
            Self::Range(range) => formatter.debug_tuple("Range").field(range).finish(),
            Self::DaysOfWeek(days) => formatter.debug_tuple("DaysOfWeek").field(days).finish(),
            Self::Interval { before, after } => formatter
                .debug_struct("Interval")
                .field("before", before)
                .field("after", after)
                .finish(),
            Self::After(day) => formatter.debug_tuple("After").field(day).finish(),
            Self::Before(day) => formatter.debug_tuple("Before").field(day).finish(),
            Self::Test(_) => formatter.write_str("Test(..)"),
        }
    }
}

/// Whether any of `matchers` matches `date`.
pub fn matches_any(matchers: &[Matcher], date: CalendarDate) -> bool {
    matchers.iter().any(|matcher| matcher.matches(date))
}

/// A modifier of the caller's, as react-day-picker's `modifiers` names one:
/// the days it marks and the name its class goes by.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomModifier {
    /// The modifier's name, such as `busy`.
    pub name: String,
    /// The days it marks.
    pub matchers: Vec<Matcher>,
}

/// The props of a picker that shape its months and its behaviour, with
/// react-day-picker's defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct DayPickerOptions {
    /// `mode`: none for a calendar that only shows days.
    pub mode: Option<DayPickerMode>,
    /// `required`: whether a click may leave nothing selected. `None` when
    /// the prop is left out, since react-day-picker writes `data-required`
    /// only when it is given.
    pub required: Option<bool>,
    /// `today`.
    pub today: CalendarDate,
    /// `weekStartsOn`, Sunday in `en-US`.
    pub week_starts_on: WeekdayIndex,
    /// `numberOfMonths`, 1 by default.
    pub number_of_months: u32,
    /// `showOutsideDays`: whether the days of the next and previous months
    /// fill the first and last weeks.
    pub show_outside_days: bool,
    /// `fixedWeeks`: six weeks in every month.
    pub fixed_weeks: bool,
    /// `showWeekNumber`.
    pub show_week_number: bool,
    /// `disabled`.
    pub disabled: Vec<Matcher>,
    /// `hidden`.
    pub hidden: Vec<Matcher>,
    /// `modifiers`, in the caller's order.
    pub modifiers: Vec<CustomModifier>,
    /// `startMonth`: the first month the picker may show.
    pub start_month: Option<CalendarDate>,
    /// `endMonth`: the last month the picker may show.
    pub end_month: Option<CalendarDate>,
    /// `disableNavigation`.
    pub disable_navigation: bool,
    /// `pagedNavigation`: the buttons move by `number_of_months`.
    pub paged_navigation: bool,
    /// `min`: the fewest days a range spans or a multiple selection holds.
    pub min: u32,
    /// `max`: the most days a range spans or a multiple selection holds,
    /// none when 0.
    pub max: u32,
    /// `dir="rtl"`: the left and right arrows swap.
    pub is_rtl: bool,
    /// `excludeDisabled`: a range that would hold a disabled day starts
    /// again from the clicked day.
    pub exclude_disabled: bool,
    /// Whether the caption shows a year dropdown (`captionLayout` of
    /// `dropdown` or `dropdown-years`): the months then stop a century
    /// before today and at the end of today's year, unless `start_month`
    /// and `end_month` say otherwise.
    pub has_year_dropdown: bool,
}

impl DayPickerOptions {
    /// react-day-picker's defaults, with `today` given.
    pub fn new(today: CalendarDate) -> Self {
        Self {
            mode: None,
            required: None,
            today,
            week_starts_on: SUNDAY,
            number_of_months: 1,
            show_outside_days: false,
            fixed_weeks: false,
            show_week_number: false,
            disabled: Vec::new(),
            hidden: Vec::new(),
            modifiers: Vec::new(),
            start_month: None,
            end_month: None,
            disable_navigation: false,
            paged_navigation: false,
            min: 0,
            max: 0,
            is_rtl: false,
            exclude_disabled: false,
            has_year_dropdown: false,
        }
    }

    /// Whether a click may leave nothing selected.
    pub fn is_required(&self) -> bool {
        self.required.unwrap_or(false)
    }

    /// Whether the days take clicks: a picker with a mode.
    pub fn is_interactive(&self) -> bool {
        self.mode.is_some()
    }

    /// The first day the picker may reach: the first day of `start_month`,
    /// else, with a year dropdown, the first day of the year a century
    /// before today, as `getNavMonths` finds it.
    pub fn nav_start(&self) -> Option<CalendarDate> {
        if let Some(start) = self.start_month {
            return Some(start.start_of_month());
        }
        if !self.has_year_dropdown {
            return None;
        }
        let century_ago = self.today.add_years(-DROPDOWN_YEARS_BACK);
        Some(century_ago.start_of_year())
    }

    /// The last day the picker may reach: the last day of `end_month`,
    /// else, with a year dropdown, the last day of today's year.
    pub fn nav_end(&self) -> Option<CalendarDate> {
        if let Some(end) = self.end_month {
            return Some(end.end_of_month());
        }
        if !self.has_year_dropdown {
            return None;
        }
        let year_start = self.today.start_of_year();
        let december = year_start.add_months(MONTHS_AFTER_JANUARY);
        Some(december.end_of_month())
    }
}

/// A day as a month of the picker shows it: the same date can show in two
/// months, as an outside day of one and a day of the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CalendarDay {
    /// The day.
    pub date: CalendarDate,
    /// The first day of the month that shows it.
    pub display_month: CalendarDate,
}

impl CalendarDay {
    /// `date` as `display_month`'s grid shows it.
    pub fn new(date: CalendarDate, display_month: CalendarDate) -> Self {
        let display_month = display_month.start_of_month();
        Self {
            date,
            display_month,
        }
    }

    /// Whether the day belongs to another month than the one showing it.
    pub fn is_outside(self) -> bool {
        let is_same_month = self.date.is_same_month(self.display_month);
        !is_same_month
    }

    /// The day as `data-day` writes it, such as `2026-11-20`.
    pub fn iso_date(self) -> String {
        self.date.iso_string()
    }

    /// The day's own month, as `data-month` writes it, such as `2026-12`.
    pub fn date_month_id(self) -> String {
        self.date.month_id()
    }

    /// The month that shows the day, such as `2026-11`.
    pub fn display_month_id(self) -> String {
        self.display_month.month_id()
    }

    /// The day's key in its grid, as react-day-picker keys its cells.
    pub fn key(self) -> String {
        let iso_date = self.iso_date();
        let display_month_id = self.display_month_id();
        format!("{iso_date}_{display_month_id}")
    }
}

/// A week of a month's grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarWeek {
    /// The week's number in its year, as date-fns' `getWeek` counts it.
    pub number: u32,
    /// Its seven days.
    pub days: Vec<CalendarDay>,
}

/// A month the picker shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarMonth {
    /// Its first day.
    pub date: CalendarDate,
    /// Its weeks, from the week holding its first day.
    pub weeks: Vec<CalendarWeek>,
}

impl CalendarMonth {
    /// Every day of its grid, week after week.
    pub fn days(&self) -> impl Iterator<Item = &CalendarDay> {
        self.weeks.iter().flat_map(|week| week.days.iter())
    }
}

/// The first day of the week-numbering year `date` falls in, as date-fns'
/// `startOfWeekYear` finds it.
fn start_of_week_year(year: i32, week_starts_on: WeekdayIndex) -> Option<CalendarDate> {
    let first_week_day = CalendarDate::new(year, 1, FIRST_WEEK_CONTAINS_DATE)?;
    Some(first_week_day.start_of_week(week_starts_on))
}

/// The week number of `date`, as date-fns' `getWeek` gives it for weeks
/// that start on `week_starts_on`, the first holding 1 January.
pub fn week_number(date: CalendarDate, week_starts_on: WeekdayIndex) -> u32 {
    let year = date.year();
    let next_year = year + 1;
    let start_of_next = start_of_week_year(next_year, week_starts_on);
    let start_of_this = start_of_week_year(year, week_starts_on);
    let previous_year = year - 1;
    let start_of_previous = start_of_week_year(previous_year, week_starts_on);
    let mut week_year_start = start_of_previous;
    let is_in_this_year = start_of_this.is_some_and(|start| date >= start);
    if is_in_this_year {
        week_year_start = start_of_this;
    }
    let is_in_next_year = start_of_next.is_some_and(|start| date >= start);
    if is_in_next_year {
        week_year_start = start_of_next;
    }
    let Some(week_year_start) = week_year_start else {
        return 1;
    };
    let week_start = date.start_of_week(week_starts_on);
    let days = week_start.days_since(week_year_start);
    let weeks = days / DAYS_PER_WEEK as i64;
    let number = weeks + 1;
    number as u32
}

/// The months on show from `first_month`, as `getDisplayMonths` lists them.
fn display_months(first_month: CalendarDate, options: &DayPickerOptions) -> Vec<CalendarDate> {
    let nav_end = options.nav_end();
    let mut months = Vec::new();
    for index in 0..options.number_of_months {
        let month = first_month.add_months(index as i32);
        let is_past_end = nav_end.is_some_and(|end| month > end);
        if is_past_end {
            break;
        }
        months.push(month);
    }
    months
}

/// The days of `month`'s grid, as `getDates` and `getMonths` list them: its
/// whole weeks, and with `fixed_weeks` the days after them up to six weeks.
fn month_dates(month: CalendarDate, options: &DayPickerOptions) -> Vec<CalendarDate> {
    let week_starts_on = options.week_starts_on;
    let first = month.start_of_week(week_starts_on);
    let month_end = month.end_of_month();
    let last = month_end.end_of_week(week_starts_on);
    let span = last.days_since(first);
    let span_days = span as usize;
    let mut count = span_days + 1;
    let needs_more_weeks = options.fixed_weeks && count < FIXED_WEEK_DAYS;
    if needs_more_weeks {
        count = FIXED_WEEK_DAYS;
    }
    let mut dates = Vec::with_capacity(count);
    for offset in 0..count {
        let date = first.add_days(offset as i64);
        dates.push(date);
    }
    dates
}

/// The months the picker shows from `first_month`, with their weeks.
pub fn calendar_months(
    first_month: CalendarDate,
    options: &DayPickerOptions,
) -> Vec<CalendarMonth> {
    let first_month = first_month.start_of_month();
    let mut months = Vec::new();
    for month in display_months(first_month, options) {
        let dates = month_dates(month, options);
        let mut weeks = Vec::new();
        for chunk in dates.chunks(DAYS_PER_WEEK) {
            let days: Vec<CalendarDay> = chunk
                .iter()
                .map(|date| CalendarDay::new(*date, month))
                .collect();
            let number = week_number(chunk[0], options.week_starts_on);
            weeks.push(CalendarWeek { number, days });
        }
        months.push(CalendarMonth { date: month, weeks });
    }
    months
}

/// The month the picker opens on, as `getInitialMonth` finds it: `month`,
/// else `default_month`, else today's, kept within the months it may show.
pub fn initial_month(
    month: Option<CalendarDate>,
    default_month: Option<CalendarDate>,
    options: &DayPickerOptions,
) -> CalendarDate {
    let asked = month.or(default_month);
    let mut initial = asked.unwrap_or(options.today);
    let shown = options.number_of_months as i32;
    let last_offset = shown - 1;
    if let Some(end) = options.nav_end() {
        let months_to_end = end.months_since(initial);
        let is_too_late = months_to_end < last_offset;
        if is_too_late {
            initial = end.add_months(-last_offset);
        }
    }
    if let Some(start) = options.nav_start() {
        let months_from_start = initial.months_since(start);
        let is_too_early = months_from_start < 0;
        if is_too_early {
            initial = start;
        }
    }
    initial.start_of_month()
}

fn navigation_step(options: &DayPickerOptions) -> i32 {
    if options.paged_navigation {
        return options.number_of_months as i32;
    }
    1
}

/// The month the previous button shows, none when the picker may not go
/// back, as `getPreviousMonth` finds it.
pub fn previous_month(
    first_month: CalendarDate,
    options: &DayPickerOptions,
) -> Option<CalendarDate> {
    if options.disable_navigation {
        return None;
    }
    let step = navigation_step(options);
    let month = first_month.start_of_month();
    if let Some(start) = options.nav_start() {
        let months_after_start = month.months_since(start);
        let is_at_start = months_after_start <= 0;
        if is_at_start {
            return None;
        }
    }
    Some(month.add_months(-step))
}

/// The month the next button shows, none when the picker may not go on, as
/// `getNextMonth` finds it.
pub fn next_month(first_month: CalendarDate, options: &DayPickerOptions) -> Option<CalendarDate> {
    if options.disable_navigation {
        return None;
    }
    let step = navigation_step(options);
    let month = first_month.start_of_month();
    if let Some(end) = options.nav_end() {
        let months_to_end = end.months_since(first_month);
        let shown = options.number_of_months as i32;
        let is_at_end = months_to_end < shown;
        if is_at_end {
            return None;
        }
    }
    Some(month.add_months(step))
}

/// The first month to show when the picker goes to `date`'s month, kept
/// within the months it may show, as `goToMonth` finds it. None while
/// navigation is disabled.
pub fn month_to_show(date: CalendarDate, options: &DayPickerOptions) -> Option<CalendarDate> {
    if options.disable_navigation {
        return None;
    }
    let mut month = date.start_of_month();
    if let Some(start) = options.nav_start() {
        let first_allowed = start.start_of_month();
        let is_too_early = month < first_allowed;
        if is_too_early {
            month = first_allowed;
        }
    }
    if let Some(end) = options.nav_end() {
        let last_allowed = end.start_of_month();
        let is_too_late = month > last_allowed;
        if is_too_late {
            month = last_allowed;
        }
    }
    Some(month)
}

/// A choice of a caption's dropdown, as react-day-picker's
/// `DropdownOption`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownOption {
    /// The month's index from 0, or the year.
    pub value: i32,
    /// The text the choice shows.
    pub label: String,
    /// Whether the choice is out of the months the picker may show.
    pub disabled: bool,
}

/// The months of `display_month`'s year a month dropdown offers, the ones
/// out of reach disabled, as `getMonthOptions` lists them.
pub fn month_options(
    display_month: CalendarDate,
    options: &DayPickerOptions,
) -> Vec<DropdownOption> {
    let nav_start = options.nav_start();
    let nav_end = options.nav_end();
    let first_allowed = nav_start.map(CalendarDate::start_of_month);
    let last_allowed = nav_end.map(CalendarDate::start_of_month);
    let january = display_month.start_of_year();
    let mut choices = Vec::new();
    for index in 0..=MONTHS_AFTER_JANUARY {
        let month = january.add_months(index);
        let is_too_early = first_allowed.is_some_and(|first| month < first);
        let is_too_late = last_allowed.is_some_and(|last| month > last);
        let disabled = is_too_early || is_too_late;
        let label = format_month_dropdown(month).to_string();
        choices.push(DropdownOption {
            value: index,
            label,
            disabled,
        });
    }
    choices
}

/// The years a year dropdown offers, from the first the picker may reach to
/// the last, as `getYearOptions` lists them; none without both ends.
pub fn year_options(options: &DayPickerOptions) -> Vec<DropdownOption> {
    let nav_start = options.nav_start();
    let nav_end = options.nav_end();
    let (Some(start), Some(end)) = (nav_start, nav_end) else {
        return Vec::new();
    };
    let first_january = start.start_of_year();
    let first_year = start.year();
    let mut choices = Vec::new();
    for year in first_year..=end.year() {
        let years_on = year - first_year;
        let shown = first_january.add_years(years_on);
        let label = format_year_dropdown(shown);
        choices.push(DropdownOption {
            value: year,
            label,
            disabled: false,
        });
    }
    choices
}

/// The month a month dropdown goes to: the month at `month_index` (from 0)
/// in `display_month`'s year, as `handleMonthChange` finds it.
pub fn with_month_index(display_month: CalendarDate, month_index: i32) -> CalendarDate {
    let january = display_month.start_of_year();
    january.add_months(month_index)
}

/// The month a year dropdown goes to: `display_month` in `year`, as
/// `handleYearChange` finds it.
pub fn with_year(display_month: CalendarDate, year: i32) -> CalendarDate {
    let first_day = display_month.start_of_month();
    let years_on = year - first_day.year();
    first_day.add_years(years_on)
}

/// The seven days whose names head the columns, from the first day of the
/// week holding today, as `getWeekdays` lists them.
pub fn weekdays(options: &DayPickerOptions) -> Vec<CalendarDate> {
    let start = options.today.start_of_week(options.week_starts_on);
    let mut days = Vec::with_capacity(DAYS_PER_WEEK);
    for offset in 0..DAYS_PER_WEEK {
        let day = start.add_days(offset as i64);
        days.push(day);
    }
    days
}

/// What a day is before the focus and the selection, as
/// `createGetModifiers` finds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayFlags {
    /// A `disabled` matcher matches it.
    pub disabled: bool,
    /// A `hidden` matcher matches it, it lies outside the months the picker
    /// may show, or it is an outside day the picker leaves out.
    pub hidden: bool,
    /// It belongs to another month than the one showing it.
    pub outside: bool,
    /// It is today.
    pub today: bool,
}

/// What `day` is, as `createGetModifiers` finds it.
pub fn day_flags(day: CalendarDay, options: &DayPickerOptions) -> DayFlags {
    let date = day.date;
    let outside = day.is_outside();
    let disabled = matches_any(&options.disabled, date);
    let is_hidden_by_matcher = matches_any(&options.hidden, date);
    let nav_start = options.nav_start();
    let nav_end = options.nav_end();
    let is_before_start = nav_start.is_some_and(|start| date < start);
    let is_after_end = nav_end.is_some_and(|end| date > end);
    let is_left_out = !options.show_outside_days && outside;
    let hidden = is_hidden_by_matcher || is_before_start || is_after_end || is_left_out;
    let today = date == options.today;
    DayFlags {
        disabled,
        hidden,
        outside,
        today,
    }
}

/// The names of the caller's modifiers that mark `date`, in their order.
pub fn custom_modifiers_of(date: CalendarDate, options: &DayPickerOptions) -> Vec<String> {
    let mut names = Vec::new();
    for modifier in &options.modifiers {
        let is_marked = matches_any(&modifier.matchers, date);
        if is_marked {
            names.push(modifier.name.clone());
        }
    }
    names
}

/// Everything a day is when it is drawn, as react-day-picker gathers its
/// modifiers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayState {
    /// The day has the focus.
    pub focused: bool,
    /// What the day is before the focus and the selection.
    pub flags: DayFlags,
    /// The caller's modifiers that mark it.
    pub custom: Vec<String>,
    /// It is selected.
    pub selected: bool,
    /// It starts the range.
    pub range_start: bool,
    /// It ends a range.
    pub range_end: bool,
    /// It lies inside a range, its ends left out.
    pub range_middle: bool,
}

impl DayState {
    /// Whether the day's button is `disabled`: a disabled day, unless it
    /// has the focus, which it would lose.
    pub fn is_button_disabled(&self) -> bool {
        let is_disabled = self.flags.disabled;
        is_disabled && !self.focused
    }

    /// Whether the day's button is `aria-disabled`: a disabled day that has
    /// the focus.
    pub fn is_button_aria_disabled(&self) -> bool {
        let is_disabled = self.flags.disabled;
        is_disabled && self.focused
    }

    /// The label of the day's button, as `labelDayButton` writes it.
    pub fn button_label(&self, date: CalendarDate) -> String {
        let is_today = self.flags.today;
        label_day_button(date, is_today, self.selected)
    }
}

/// Everything `day` is, given the selection and the focused day.
pub fn day_state(
    day: CalendarDay,
    options: &DayPickerOptions,
    selection: Option<&DaySelection>,
    focused: Option<CalendarDay>,
) -> DayState {
    let flags = day_flags(day, options);
    let custom = custom_modifiers_of(day.date, options);
    let is_focused_day = focused == Some(day);
    let focused = is_focused_day && !flags.hidden;
    let selected = selection.is_some_and(|chosen| chosen.is_selected(day.date));
    let mut state = DayState {
        focused,
        flags,
        custom,
        selected,
        ..DayState::default()
    };
    let range = selection.and_then(DaySelection::range);
    let Some(range) = range else {
        return state;
    };
    let date = day.date;
    let is_whole = range.from.is_some() && range.to.is_some();
    state.range_start = is_whole && range.from == Some(date);
    state.range_end = is_whole && range.to == Some(date);
    state.range_middle = range_includes_date(&range, date, true);
    state
}

/// The classes of a day's cell, as `getClassNamesForModifiers` lists them:
/// the day's own, then each modifier's that applies, in react-day-picker's
/// order. A caller's class for a modifier (`modifiers_class_names`) wins
/// over the picker's.
pub fn day_classes(
    state: &DayState,
    class_names: &DayPickerClassNames,
    modifiers_class_names: &[(String, String)],
) -> String {
    let day_class = class_names.get(DayPickerPart::Day);
    let mut classes = vec![day_class.to_string()];
    let flags = state.flags;
    let built_in = [
        ("focused", state.focused, DayPickerPart::Focused),
        ("disabled", flags.disabled, DayPickerPart::Disabled),
        ("hidden", flags.hidden, DayPickerPart::Hidden),
        ("outside", flags.outside, DayPickerPart::Outside),
        ("today", flags.today, DayPickerPart::Today),
    ];
    for (name, is_active, part) in built_in {
        push_modifier_class(
            &mut classes,
            name,
            is_active,
            Some(part),
            class_names,
            modifiers_class_names,
        );
    }
    for name in &state.custom {
        push_modifier_class(
            &mut classes,
            name,
            true,
            None,
            class_names,
            modifiers_class_names,
        );
    }
    let selection_states = [
        ("selected", state.selected, DayPickerPart::Selected),
        ("range_start", state.range_start, DayPickerPart::RangeStart),
        ("range_end", state.range_end, DayPickerPart::RangeEnd),
        (
            "range_middle",
            state.range_middle,
            DayPickerPart::RangeMiddle,
        ),
    ];
    for (name, is_active, part) in selection_states {
        push_modifier_class(
            &mut classes,
            name,
            is_active,
            Some(part),
            class_names,
            modifiers_class_names,
        );
    }
    classes.join(" ")
}

/// The caller's class for a modifier, when it gives a class that is not
/// empty: an empty one falls back to the picker's, as in JavaScript.
fn caller_class_of<'a>(
    name: &str,
    modifiers_class_names: &'a [(String, String)],
) -> Option<&'a str> {
    let found = modifiers_class_names.iter().find(|(key, _)| key == name);
    let class = found.map(|(_, classes)| classes.as_str());
    class.filter(|class| !class.is_empty())
}

fn push_modifier_class(
    classes: &mut Vec<String>,
    name: &str,
    is_active: bool,
    part: Option<DayPickerPart>,
    class_names: &DayPickerClassNames,
    modifiers_class_names: &[(String, String)],
) {
    if !is_active {
        return;
    }
    let caller_class = caller_class_of(name, modifiers_class_names);
    let picker_class = part.map(|part| class_names.get(part));
    let chosen = caller_class.or(picker_class);
    let Some(chosen) = chosen else {
        return;
    };
    let is_empty = chosen.is_empty();
    if is_empty {
        return;
    }
    classes.push(chosen.to_string());
}

/// Whether the focus may rest on a day with these flags.
pub fn is_focusable(flags: DayFlags) -> bool {
    let is_blocked = flags.disabled || flags.hidden || flags.outside;
    !is_blocked
}

/// The day that takes the focus when Tab reaches the grid, as
/// `calculateFocusTarget` finds it: the day focused last, else the first
/// selected day, else today, else the first day the focus may rest on.
pub fn focus_target(
    months: &[CalendarMonth],
    options: &DayPickerOptions,
    selection: Option<&DaySelection>,
    last_focused: Option<CalendarDay>,
) -> Option<CalendarDay> {
    const NONE: i32 = -1;
    const TODAY: i32 = 0;
    const SELECTED: i32 = 1;
    const LAST_FOCUSED: i32 = 2;
    let mut target = None;
    let mut priority = NONE;
    let mut first_focusable = None;
    for month in months {
        for day in month.days() {
            let flags = day_flags(*day, options);
            let focusable = is_focusable(flags);
            if !focusable {
                continue;
            }
            if first_focusable.is_none() {
                first_focusable = Some(*day);
            }
            let is_last_focused = last_focused == Some(*day);
            let is_selected = selection.is_some_and(|chosen| chosen.is_selected(day.date));
            if is_last_focused && priority < LAST_FOCUSED {
                target = Some(*day);
                priority = LAST_FOCUSED;
                continue;
            }
            if is_selected && priority < SELECTED {
                target = Some(*day);
                priority = SELECTED;
                continue;
            }
            if flags.today && priority < TODAY {
                target = Some(*day);
                priority = TODAY;
            }
        }
    }
    target.or(first_focusable)
}

/// How far a key moves the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusUnit {
    /// A day.
    Day,
    /// A week.
    Week,
    /// A month.
    Month,
    /// A year.
    Year,
    /// To the first day of the week.
    StartOfWeek,
    /// To the last day of the week.
    EndOfWeek,
}

/// Which way a key moves the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusDirection {
    /// Towards earlier days.
    Before,
    /// Towards later days.
    After,
}

/// A move of the focus a key asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusMove {
    /// How far.
    pub unit: FocusUnit,
    /// Which way.
    pub direction: FocusDirection,
}

fn unit_with_shift(shift: bool, plain: FocusUnit, shifted: FocusUnit) -> FocusUnit {
    if shift {
        return shifted;
    }
    plain
}

fn horizontal_direction(is_rtl: bool, towards_later: bool) -> FocusDirection {
    let goes_later = towards_later != is_rtl;
    if goes_later {
        return FocusDirection::After;
    }
    FocusDirection::Before
}

/// How far a key moves the focus: the arrows by a day or a week, by a month
/// or a year with Shift; Page Up and Page Down by a month, by a year with
/// Shift; Home and End to the ends of the week.
fn focus_unit_of(key: &str, shift: bool) -> Option<FocusUnit> {
    let unit = match key {
        "ArrowLeft" | "ArrowRight" => unit_with_shift(shift, FocusUnit::Day, FocusUnit::Month),
        "ArrowUp" | "ArrowDown" => unit_with_shift(shift, FocusUnit::Week, FocusUnit::Year),
        "PageUp" | "PageDown" => unit_with_shift(shift, FocusUnit::Month, FocusUnit::Year),
        "Home" => FocusUnit::StartOfWeek,
        "End" => FocusUnit::EndOfWeek,
        _ => return None,
    };
    Some(unit)
}

/// Which way a key moves the focus; in a right-to-left page the left arrow
/// goes to later days.
fn focus_direction_of(key: &str, is_rtl: bool) -> Option<FocusDirection> {
    let direction = match key {
        "ArrowLeft" => horizontal_direction(is_rtl, false),
        "ArrowRight" => horizontal_direction(is_rtl, true),
        "ArrowUp" | "PageUp" | "Home" => FocusDirection::Before,
        "ArrowDown" | "PageDown" | "End" => FocusDirection::After,
        _ => return None,
    };
    Some(direction)
}

/// The move a key asks for on a day's button, as react-day-picker's key map
/// gives it. None for any other key.
pub fn focus_move_of(key: &str, shift: bool, is_rtl: bool) -> Option<FocusMove> {
    let unit = focus_unit_of(key, shift)?;
    let direction = focus_direction_of(key, is_rtl)?;
    Some(FocusMove { unit, direction })
}

fn step_of(direction: FocusDirection) -> i32 {
    match direction {
        FocusDirection::Before => -1,
        FocusDirection::After => 1,
    }
}

/// The day a move lands on before the disabled and hidden days are skipped,
/// kept within the days the picker may show, as `getFocusableDate` finds it.
fn focusable_date(
    focus_move: FocusMove,
    from: CalendarDate,
    options: &DayPickerOptions,
) -> CalendarDate {
    let step = step_of(focus_move.direction);
    let wide_step = i64::from(step);
    let week_starts_on = options.week_starts_on;
    let moved = match focus_move.unit {
        FocusUnit::Day => from.add_days(wide_step),
        FocusUnit::Week => from.add_weeks(wide_step),
        FocusUnit::Month => from.add_months(step),
        FocusUnit::Year => from.add_years(step),
        FocusUnit::StartOfWeek => from.start_of_week(week_starts_on),
        FocusUnit::EndOfWeek => from.end_of_week(week_starts_on),
    };
    let goes_back = focus_move.direction == FocusDirection::Before;
    if goes_back {
        let Some(start) = options.nav_start() else {
            return moved;
        };
        return moved.max(start);
    }
    let Some(end) = options.nav_end() else {
        return moved;
    };
    moved.min(end)
}

/// The day a move gives the focus to, skipping disabled and hidden days, as
/// `getNextFocus` finds it. The day shows in its own month.
pub fn next_focus(
    focus_move: FocusMove,
    from: CalendarDay,
    options: &DayPickerOptions,
) -> Option<CalendarDay> {
    let mut reference = from.date;
    for _ in 0..=MOST_FOCUS_ATTEMPTS {
        let date = focusable_date(focus_move, reference, options);
        let is_disabled = matches_any(&options.disabled, date);
        let is_hidden = matches_any(&options.hidden, date);
        let is_blocked = is_disabled || is_hidden;
        if !is_blocked {
            return Some(CalendarDay::new(date, date));
        }
        reference = date;
    }
    None
}

/// Where a key press leaves the picker: the day that takes the focus, and
/// the first month to show when that day is not on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusStep {
    /// The day that takes the focus.
    pub day: CalendarDay,
    /// The first month to show, when the picker turns to another month.
    pub month: Option<CalendarDate>,
}

fn month_shows(month: &CalendarMonth, day: CalendarDay) -> bool {
    month.days().any(|shown| *shown == day)
}

fn is_on_show(day: CalendarDay, months: &[CalendarMonth]) -> bool {
    months.iter().any(|month| month_shows(month, day))
}

/// Where a move from `focused` leaves the picker, as `moveFocus` and
/// `goToDay` do it: none when the move finds no day, or would leave the
/// months on show while navigation is disabled. The part stops the key's
/// default action and its propagation for every key `focus_move_of` maps,
/// even when the focus stays.
pub fn step_focus(
    focus_move: FocusMove,
    focused: CalendarDay,
    first_month: CalendarDate,
    options: &DayPickerOptions,
) -> Option<FocusStep> {
    let day = next_focus(focus_move, focused, options)?;
    let months = calendar_months(first_month, options);
    let shows_day = is_on_show(day, &months);
    if shows_day {
        return Some(FocusStep { day, month: None });
    }
    if options.disable_navigation {
        return None;
    }
    let month = month_to_show(day.date, options);
    Some(FocusStep { day, month })
}
