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

pub const SUNDAY: WeekdayIndex = 0;
const DAYS_PER_WEEK: usize = 7;
const FIXED_WEEK_DAYS: usize = 42;
const MOST_FOCUS_ATTEMPTS: u32 = 365;
const FIRST_WEEK_CONTAINS_DATE: u32 = 1;
const DROPDOWN_YEARS_BACK: i32 = 100;
const MONTHS_AFTER_JANUARY: i32 = 11;
pub const CAPTION_STATUS_STYLE: &str = "border:0;clip:rect(0 0 0 0);height:1px;margin:-1px;overflow:hidden;padding:0;position:absolute;width:1px;white-space:nowrap;word-wrap:normal";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayPickerMode {
    Single,
    Multiple,
    Range,
}

impl DayPickerMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multiple",
            Self::Range => "range",
        }
    }

    pub fn is_multiselectable(self) -> bool {
        matches!(self, Self::Multiple | Self::Range)
    }
}

#[derive(Clone)]
pub enum Matcher {
    Always(bool),
    Date(CalendarDate),
    Dates(Vec<CalendarDate>),
    Range(DateRange),
    DaysOfWeek(Vec<WeekdayIndex>),
    Interval {
        before: CalendarDate,
        after: CalendarDate,
    },
    After(CalendarDate),
    Before(CalendarDate),
    Test(Arc<dyn Fn(CalendarDate) -> bool + Send + Sync>),
}

impl Matcher {
    pub fn test(test: impl Fn(CalendarDate) -> bool + Send + Sync + 'static) -> Self {
        Self::Test(Arc::new(test))
    }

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

pub fn matches_any(matchers: &[Matcher], date: CalendarDate) -> bool {
    matchers.iter().any(|matcher| matcher.matches(date))
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomModifier {
    pub name: String,
    pub matchers: Vec<Matcher>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DayPickerOptions {
    pub mode: Option<DayPickerMode>,
    pub required: Option<bool>,
    pub today: CalendarDate,
    pub week_starts_on: WeekdayIndex,
    pub number_of_months: u32,
    pub show_outside_days: bool,
    pub fixed_weeks: bool,
    pub show_week_number: bool,
    pub disabled: Vec<Matcher>,
    pub hidden: Vec<Matcher>,
    pub modifiers: Vec<CustomModifier>,
    pub start_month: Option<CalendarDate>,
    pub end_month: Option<CalendarDate>,
    pub disable_navigation: bool,
    pub paged_navigation: bool,
    pub min: u32,
    pub max: u32,
    pub is_rtl: bool,
    pub exclude_disabled: bool,
    pub has_year_dropdown: bool,
}

impl DayPickerOptions {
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

    pub fn is_required(&self) -> bool {
        self.required.unwrap_or(false)
    }

    pub fn is_interactive(&self) -> bool {
        self.mode.is_some()
    }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CalendarDay {
    pub date: CalendarDate,
    pub display_month: CalendarDate,
}

impl CalendarDay {
    pub fn new(date: CalendarDate, display_month: CalendarDate) -> Self {
        let display_month = display_month.start_of_month();
        Self {
            date,
            display_month,
        }
    }

    pub fn is_outside(self) -> bool {
        let is_same_month = self.date.is_same_month(self.display_month);
        !is_same_month
    }

    pub fn iso_date(self) -> String {
        self.date.iso_string()
    }

    pub fn date_month_id(self) -> String {
        self.date.month_id()
    }

    pub fn display_month_id(self) -> String {
        self.display_month.month_id()
    }

    pub fn key(self) -> String {
        let iso_date = self.iso_date();
        let display_month_id = self.display_month_id();
        format!("{iso_date}_{display_month_id}")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarWeek {
    pub number: u32,
    pub days: Vec<CalendarDay>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarMonth {
    pub date: CalendarDate,
    pub weeks: Vec<CalendarWeek>,
}

impl CalendarMonth {
    pub fn days(&self) -> impl Iterator<Item = &CalendarDay> {
        self.weeks.iter().flat_map(|week| week.days.iter())
    }
}

fn start_of_week_year(year: i32, week_starts_on: WeekdayIndex) -> Option<CalendarDate> {
    let first_week_day = CalendarDate::new(year, 1, FIRST_WEEK_CONTAINS_DATE)?;
    Some(first_week_day.start_of_week(week_starts_on))
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownOption {
    pub value: i32,
    pub label: String,
    pub disabled: bool,
}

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

pub fn with_month_index(display_month: CalendarDate, month_index: i32) -> CalendarDate {
    let january = display_month.start_of_year();
    january.add_months(month_index)
}

pub fn with_year(display_month: CalendarDate, year: i32) -> CalendarDate {
    let first_day = display_month.start_of_month();
    let years_on = year - first_day.year();
    first_day.add_years(years_on)
}

pub fn weekdays(options: &DayPickerOptions) -> Vec<CalendarDate> {
    let start = options.today.start_of_week(options.week_starts_on);
    let mut days = Vec::with_capacity(DAYS_PER_WEEK);
    for offset in 0..DAYS_PER_WEEK {
        let day = start.add_days(offset as i64);
        days.push(day);
    }
    days
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayFlags {
    pub disabled: bool,
    pub hidden: bool,
    pub outside: bool,
    pub today: bool,
}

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayState {
    pub focused: bool,
    pub flags: DayFlags,
    pub custom: Vec<String>,
    pub selected: bool,
    pub range_start: bool,
    pub range_end: bool,
    pub range_middle: bool,
}

impl DayState {
    pub fn is_button_disabled(&self) -> bool {
        let is_disabled = self.flags.disabled;
        is_disabled && !self.focused
    }

    pub fn is_button_aria_disabled(&self) -> bool {
        let is_disabled = self.flags.disabled;
        is_disabled && self.focused
    }

    pub fn button_label(&self, date: CalendarDate) -> String {
        let is_today = self.flags.today;
        label_day_button(date, is_today, self.selected)
    }
}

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

pub fn is_focusable(flags: DayFlags) -> bool {
    let is_blocked = flags.disabled || flags.hidden || flags.outside;
    !is_blocked
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusUnit {
    Day,
    Week,
    Month,
    Year,
    StartOfWeek,
    EndOfWeek,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusDirection {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusMove {
    pub unit: FocusUnit,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusStep {
    pub day: CalendarDay,
    pub month: Option<CalendarDate>,
}

fn month_shows(month: &CalendarMonth, day: CalendarDay) -> bool {
    month.days().any(|shown| *shown == day)
}

fn is_on_show(day: CalendarDay, months: &[CalendarMonth]) -> bool {
    months.iter().any(|month| month_shows(month, day))
}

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
