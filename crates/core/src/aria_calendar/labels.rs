use super::CalendarRange;
use crate::date::CalendarDate;
use crate::date_format::{full_date, full_date_range};

pub const LABEL_PREVIOUS: &str = "Previous";

pub const LABEL_NEXT: &str = "Next";

pub const LABEL_FIRST_AVAILABLE_DATE: &str = "First available date";

pub const LABEL_LAST_AVAILABLE_DATE: &str = "Last available date";

pub const PROMPT_START_RANGE: &str = "Click to start selecting date range";

pub const PROMPT_FINISH_RANGE: &str = "Click to finish selecting date range";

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

pub(super) struct CellLabel {
    pub date: CalendarDate,
    pub range_description: String,
    pub is_today: bool,
    pub is_selected: bool,
    pub is_min: bool,
    pub is_max: bool,
}

impl CellLabel {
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

    fn today_label(&self, label: String) -> String {
        if self.is_selected {
            return format!("Today, {label} selected");
        }
        format!("Today, {label}")
    }
}
