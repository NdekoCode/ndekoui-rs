use super::labels::{
    CellLabel, PROMPT_FINISH_RANGE, PROMPT_START_RANGE, selected_date_description,
};
use super::{AriaCalendarOptions, CalendarRange, CalendarView, RangeAnchor};
use crate::date::CalendarDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarValue {
    Single(Option<CalendarDate>),
    Range {
        value: Option<CalendarRange>,
        anchor: RangeAnchor,
    },
}

pub struct CalendarCells<'a> {
    pub options: AriaCalendarOptions,
    pub view: CalendarView,
    pub is_focused: bool,
    pub value: CalendarValue,
    pub is_unavailable: &'a dyn Fn(CalendarDate) -> bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellState {
    pub date: CalendarDate,
    pub is_focused: bool,
    pub is_selected: bool,
    pub is_disabled: bool,
    pub is_unavailable: bool,
    pub is_outside_visible_range: bool,
    pub is_outside_month: bool,
    pub is_selection_start: bool,
    pub is_selection_end: bool,
    pub is_invalid: bool,
    pub is_today: bool,
    pub tab_index: Option<i32>,
    pub label: String,
    pub range_prompt: Option<&'static str>,
}

impl CellState {
    pub fn is_selectable(&self) -> bool {
        let is_blocked = self.is_disabled || self.is_unavailable;
        !is_blocked
    }

    pub fn text(&self) -> String {
        self.date.day().to_string()
    }
}

impl CalendarCells<'_> {
    pub fn highlighted(&self) -> Option<CalendarRange> {
        match self.value {
            CalendarValue::Single(value) => value.map(|day| CalendarRange::between(day, day)),
            CalendarValue::Range { value, anchor } => {
                anchor.highlighted(self.view.focused_date, value)
            }
        }
    }

    pub fn is_picking(&self) -> bool {
        match self.value {
            CalendarValue::Single(_) => false,
            CalendarValue::Range { anchor, .. } => anchor.date.is_some(),
        }
    }

    pub fn selected_date_description(&self) -> String {
        let selected = self.highlighted();
        let is_picking = self.is_picking();
        selected_date_description(selected, is_picking)
    }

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

    fn is_refused(&self, date: CalendarDate) -> bool {
        let is_unavailable = (self.is_unavailable)(date);
        let is_out = self.options.is_out_of_bounds(date);
        is_unavailable || is_out
    }

    fn is_range_refused(&self, range: CalendarRange) -> bool {
        let is_start_refused = self.is_refused(range.start);
        let is_end_refused = self.is_refused(range.end);
        is_start_refused || is_end_refused
    }

    fn is_cell_disabled(&self, date: CalendarDate) -> bool {
        let is_shown = self.view.contains(date);
        let is_out = self.options.is_out_of_bounds(date);
        self.options.is_disabled || !is_shown || is_out
    }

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

fn tab_index_of(is_disabled: bool, is_on_focus: bool) -> Option<i32> {
    if is_disabled {
        return None;
    }
    if is_on_focus {
        return Some(0);
    }
    Some(-1)
}
