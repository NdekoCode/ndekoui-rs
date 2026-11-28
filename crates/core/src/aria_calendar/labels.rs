//! React Aria's calendar strings for `en-US` and the labels built from
//! them.

use super::CalendarRange;
use crate::date::CalendarDate;
use crate::date_format::{full_date, full_date_range};

/// The previous button's label.
pub const LABEL_PREVIOUS: &str = "Previous";

/// The next button's label.
pub const LABEL_NEXT: &str = "Next";

/// Added to the label of the first day that may be chosen.
pub const LABEL_FIRST_AVAILABLE_DATE: &str = "First available date";

/// Added to the label of the last day that may be chosen.
pub const LABEL_LAST_AVAILABLE_DATE: &str = "Last available date";

/// The focused cell's description while no range is being picked.
pub const PROMPT_START_RANGE: &str = "Click to start selecting date range";

/// The focused cell's description while a range is being picked.
pub const PROMPT_FINISH_RANGE: &str = "Click to finish selecting date range";

/// The calendar's and the grid's label: the caller's label and the month on
/// show, `Due date, November 2026`, or the month alone.
pub fn calendar_label(label: Option<&str>, title: &str) -> String {
    let Some(label) = label else {
        return title.to_string();
    };
    let is_empty = label.is_empty();
    if is_empty {
        return title.to_string();
    }
    format!("{label}, {title}")
}

/// What the selection is, as announced and as the first and last chosen
/// days begin their labels: `Selected Date: Friday, November 20, 2026` or
/// `Selected Range: Friday, November 20 to Tuesday, November 24, 2026`.
/// Empty while a range is being picked or when nothing is chosen
/// (`useSelectedDateDescription`).
pub fn selected_date_description(selected: Option<CalendarRange>, is_picking: bool) -> String {
    let Some(range) = selected else {
        return String::new();
    };
    if is_picking {
        return String::new();
    }
    let is_one_day = range.start == range.end;
    if is_one_day {
        let date = full_date(range.start);
        return format!("Selected Date: {date}");
    }
    let (start, end) = full_date_range(range.start, range.end);
    format!("Selected Range: {start} to {end}")
}

/// What a cell's label says about it.
pub(super) struct CellLabel {
    /// The cell's day.
    pub date: CalendarDate,
    /// The selection description that begins the label of a range's first
    /// and last days, empty for other days.
    pub range_description: String,
    /// The day is today.
    pub is_today: bool,
    /// The day is chosen.
    pub is_selected: bool,
    /// The day is the first that may be chosen.
    pub is_min: bool,
    /// The day is the last that may be chosen.
    pub is_max: bool,
}

impl CellLabel {
    /// The label: `Today, Friday, November 20, 2026 selected`.
    pub fn text(&self) -> String {
        let mut label = String::new();
        let has_description = !self.range_description.is_empty();
        if has_description {
            label.push_str(&self.range_description);
            label.push_str(", ");
        }
        let date = full_date(self.date);
        label.push_str(&date);
        if self.is_today {
            label = self.today_label(label);
        } else if self.is_selected {
            label = format!("{label} selected");
        }
        if self.is_min {
            label = format!("{label}, {LABEL_FIRST_AVAILABLE_DATE}");
        } else if self.is_max {
            label = format!("{label}, {LABEL_LAST_AVAILABLE_DATE}");
        }
        label
    }

    /// `label` for today: `Today, …`, and `selected` after it when chosen.
    fn today_label(&self, label: String) -> String {
        if self.is_selected {
            return format!("Today, {label} selected");
        }
        format!("Today, {label}")
    }
}
