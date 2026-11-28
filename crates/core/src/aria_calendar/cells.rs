//! Each cell's state and label (`useCalendarCell`), from what the calendar
//! holds.

use super::labels::{
    CellLabel, PROMPT_FINISH_RANGE, PROMPT_START_RANGE, selected_date_description,
};
use super::{AriaCalendarOptions, CalendarRange, CalendarView, RangeAnchor};
use crate::date::CalendarDate;

/// A calendar's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarValue {
    /// A calendar that chooses one day, and the day it chose.
    Single(Option<CalendarDate>),
    /// A range calendar: the chosen range and the anchor of the next one.
    Range {
        /// The chosen range.
        value: Option<CalendarRange>,
        /// The anchor while a new range is being picked.
        anchor: RangeAnchor,
    },
}

/// Everything a calendar's cells read.
pub struct CalendarCells<'a> {
    /// The limits, bounded by a range's anchor ([`RangeAnchor::bounded`]).
    pub options: AriaCalendarOptions,
    /// The month on show and the focused day.
    pub view: CalendarView,
    /// The grid holds the focus.
    pub is_focused: bool,
    /// The value.
    pub value: CalendarValue,
    /// Whether a day cannot be chosen (`isDateUnavailable`).
    pub is_unavailable: &'a dyn Fn(CalendarDate) -> bool,
}

/// Everything one cell shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellState {
    /// The cell's day.
    pub date: CalendarDate,
    /// The cell holds the focus (`data-focused`).
    pub is_focused: bool,
    /// The day is chosen, or lies in the range shown (`data-selected`).
    pub is_selected: bool,
    /// The day cannot be focused or chosen (`data-disabled`).
    pub is_disabled: bool,
    /// The day cannot be chosen (`data-unavailable`).
    pub is_unavailable: bool,
    /// The day lies outside the month on show
    /// (`data-outside-visible-range`).
    pub is_outside_visible_range: bool,
    /// The day lies outside the grid's month (`data-outside-month`).
    pub is_outside_month: bool,
    /// The day starts the range shown (`data-selection-start`).
    pub is_selection_start: bool,
    /// The day ends the range shown (`data-selection-end`).
    pub is_selection_end: bool,
    /// The day belongs to an invalid value (`data-invalid`).
    pub is_invalid: bool,
    /// The day is today (`data-today`).
    pub is_today: bool,
    /// The cell's `tabindex`: none when disabled, 0 for the focused day.
    pub tab_index: Option<i32>,
    /// The cell's label.
    pub label: String,
    /// The description of a range calendar's focused cell.
    pub range_prompt: Option<&'static str>,
}

impl CellState {
    /// Whether the day can be chosen.
    pub fn is_selectable(&self) -> bool {
        let is_blocked = self.is_disabled || self.is_unavailable;
        !is_blocked
    }

    /// The day as the cell writes it: `20`.
    pub fn text(&self) -> String {
        self.date.day().to_string()
    }
}

impl CalendarCells<'_> {
    /// The range shown: a range's anchor to the focused day, its value, or
    /// a single calendar's day.
    pub fn highlighted(&self) -> Option<CalendarRange> {
        match self.value {
            CalendarValue::Single(value) => value.map(|day| CalendarRange::between(day, day)),
            CalendarValue::Range { value, anchor } => {
                anchor.highlighted(self.view.focused_date, value)
            }
        }
    }

    /// Whether a range is being picked.
    pub fn is_picking(&self) -> bool {
        match self.value {
            CalendarValue::Single(_) => false,
            CalendarValue::Range { anchor, .. } => anchor.date.is_some(),
        }
    }

    /// What the selection is ([`selected_date_description`]).
    pub fn selected_date_description(&self) -> String {
        let selected = self.highlighted();
        let is_picking = self.is_picking();
        selected_date_description(selected, is_picking)
    }

    /// Whether the value shows as invalid (`isValueInvalid`).
    pub fn is_value_invalid(&self) -> bool {
        if self.options.is_invalid {
            return true;
        }
        match self.value {
            CalendarValue::Single(value) => value.is_some_and(|day| self.is_refused(day)),
            CalendarValue::Range { value, anchor } => {
                let is_picking = anchor.date.is_some();
                if is_picking {
                    return false;
                }
                value.is_some_and(|range| self.is_range_refused(range))
            }
        }
    }

    /// Whether `date` is unavailable or out of the limits.
    fn is_refused(&self, date: CalendarDate) -> bool {
        let is_unavailable = (self.is_unavailable)(date);
        let is_out = self.options.is_out_of_bounds(date);
        is_unavailable || is_out
    }

    /// Whether either end of `range` is unavailable or out of the limits.
    fn is_range_refused(&self, range: CalendarRange) -> bool {
        let is_start_refused = self.is_refused(range.start);
        let is_end_refused = self.is_refused(range.end);
        is_start_refused || is_end_refused
    }

    /// Whether `date` cannot be focused (`isCellDisabled`).
    fn is_cell_disabled(&self, date: CalendarDate) -> bool {
        let is_shown = self.view.contains(date);
        let is_out = self.options.is_out_of_bounds(date);
        self.options.is_disabled || !is_shown || is_out
    }

    /// Whether the calendar counts `date` as chosen (`isSelected`).
    fn is_chosen(&self, date: CalendarDate) -> bool {
        let is_cell_disabled = self.is_cell_disabled(date);
        let is_unavailable = (self.is_unavailable)(date);
        if is_cell_disabled || is_unavailable {
            return false;
        }
        match self.value {
            CalendarValue::Single(value) => value == Some(date),
            CalendarValue::Range { .. } => {
                let highlighted = self.highlighted();
                highlighted.is_some_and(|range| range.contains(date))
            }
        }
    }

    /// Whether `date` belongs to an invalid value.
    fn is_invalid_day(&self, date: CalendarDate) -> bool {
        let is_value_invalid = self.is_value_invalid();
        if !is_value_invalid {
            return false;
        }
        match self.value {
            CalendarValue::Single(value) => value == Some(date),
            CalendarValue::Range { .. } => {
                let highlighted = self.highlighted();
                highlighted.is_some_and(|range| range.contains(date))
            }
        }
    }

    /// The selection description that begins the label of a range's first
    /// and last days.
    fn range_description_of(&self, date: CalendarDate) -> String {
        let CalendarValue::Range { value, anchor } = self.value else {
            return String::new();
        };
        let is_picking = anchor.date.is_some();
        if is_picking {
            return String::new();
        }
        let Some(range) = value else {
            return String::new();
        };
        let is_end = date == range.start || date == range.end;
        if !is_end {
            return String::new();
        }
        self.selected_date_description()
    }

    /// The description of a range calendar's focused cell.
    fn range_prompt_of(&self, is_focused: bool, is_selectable: bool) -> Option<&'static str> {
        let CalendarValue::Range { anchor, .. } = self.value else {
            return None;
        };
        let can_choose = !self.options.is_read_only;
        let is_prompted = is_focused && can_choose && is_selectable;
        if !is_prompted {
            return None;
        }
        let is_picking = anchor.date.is_some();
        if is_picking {
            return Some(PROMPT_FINISH_RANGE);
        }
        Some(PROMPT_START_RANGE)
    }

    /// Everything the cell of `date` shows in the grid whose month starts on
    /// `month_start`.
    pub fn cell(&self, date: CalendarDate, month_start: CalendarDate) -> CellState {
        let is_outside_month = !month_start.is_same_month(date);
        let is_cell_disabled = self.is_cell_disabled(date);
        let is_disabled = is_cell_disabled || is_outside_month;
        let is_unavailable = (self.is_unavailable)(date);
        let is_selectable = !is_disabled && !is_unavailable;
        let is_chosen = self.is_chosen(date);
        let is_invalid = self.is_invalid_day(date);
        let is_chosen_and_selectable = is_chosen && is_selectable;
        let is_invalid_and_enabled = is_invalid && !is_disabled;
        let is_selected = is_chosen_and_selectable || is_invalid_and_enabled;
        let is_on_focus = date == self.view.focused_date;
        let is_focused = self.is_focused && is_on_focus && !is_outside_month;
        let is_today = date == self.options.today;
        let tab_index = tab_index_of(is_disabled, is_on_focus);
        let is_outside_visible_range = !self.view.contains(date);
        let highlighted = self.highlighted();
        let is_range = matches!(self.value, CalendarValue::Range { .. });
        let range_edges = highlighted.filter(|_| is_range);
        let is_selection_start = range_edges.is_some_and(|range| range.start == date);
        let is_selection_end = range_edges.is_some_and(|range| range.end == date);
        let label = CellLabel {
            date,
            range_description: self.range_description_of(date),
            is_today,
            is_selected,
            is_min: self.options.min == Some(date),
            is_max: self.options.max == Some(date),
        };
        let range_prompt = self.range_prompt_of(is_focused, is_selectable);
        CellState {
            date,
            is_focused,
            is_selected,
            is_disabled,
            is_unavailable,
            is_outside_visible_range,
            is_outside_month,
            is_selection_start,
            is_selection_end,
            is_invalid,
            is_today,
            tab_index,
            label: label.text(),
            range_prompt,
        }
    }
}

/// A cell's `tabindex`: none when disabled, 0 for the focused day, -1 for
/// the others.
fn tab_index_of(is_disabled: bool, is_on_focus: bool) -> Option<i32> {
    if is_disabled {
        return None;
    }
    if is_on_focus {
        return Some(0);
    }
    Some(-1)
}
