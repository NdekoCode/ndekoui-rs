//! The class of each part of a picker and of each modifier, as
//! react-day-picker's `classNames` names them, with its defaults
//! (`rdp-day`, `rdp-today`).
//!
//! Ported from `react-day-picker` 9.14.0, MIT License, Copyright (c)
//! 2014-2025 Giampaolo Bellavite and contributors. THIRD_PARTY_NOTICES.md
//! holds the full notice.

/// A part of the picker, or a modifier of its days, under the key
/// react-day-picker's `classNames` gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayPickerPart {
    /// `root`: the picker's element.
    Root,
    /// `chevron`: the icon of a navigation button.
    Chevron,
    /// `day`: a day's cell.
    Day,
    /// `day_button`: the button in a day's cell.
    DayButton,
    /// `caption_label`: the month's name.
    CaptionLabel,
    /// `footer`.
    Footer,
    /// `month_grid`: a month's table.
    MonthGrid,
    /// `month_caption`: the box holding the month's name.
    MonthCaption,
    /// `month`: a month.
    Month,
    /// `months`: the box holding the months and the navigation bar.
    Months,
    /// `nav`: the navigation bar.
    Nav,
    /// `button_next`.
    ButtonNext,
    /// `button_previous`.
    ButtonPrevious,
    /// `week`: a week's row.
    Week,
    /// `weeks`: the table's body.
    Weeks,
    /// `weekday`: the head of a weekday's column.
    Weekday,
    /// `weekdays`: the row of weekday heads.
    Weekdays,
    /// `week_number`: a week's number.
    WeekNumber,
    /// `week_number_header`: the head of the week numbers' column.
    WeekNumberHeader,
    /// `disabled`: a disabled day.
    Disabled,
    /// `hidden`: a hidden day.
    Hidden,
    /// `outside`: a day of another month.
    Outside,
    /// `focused`: the focused day.
    Focused,
    /// `today`.
    Today,
    /// `range_end`.
    RangeEnd,
    /// `range_middle`.
    RangeMiddle,
    /// `range_start`.
    RangeStart,
    /// `selected`.
    Selected,
}

impl DayPickerPart {
    /// Every part, in react-day-picker's order.
    pub const ALL: [DayPickerPart; 28] = [
        DayPickerPart::Root,
        DayPickerPart::Chevron,
        DayPickerPart::Day,
        DayPickerPart::DayButton,
        DayPickerPart::CaptionLabel,
        DayPickerPart::Footer,
        DayPickerPart::MonthGrid,
        DayPickerPart::MonthCaption,
        DayPickerPart::Month,
        DayPickerPart::Months,
        DayPickerPart::Nav,
        DayPickerPart::ButtonNext,
        DayPickerPart::ButtonPrevious,
        DayPickerPart::Week,
        DayPickerPart::Weeks,
        DayPickerPart::Weekday,
        DayPickerPart::Weekdays,
        DayPickerPart::WeekNumber,
        DayPickerPart::WeekNumberHeader,
        DayPickerPart::Disabled,
        DayPickerPart::Hidden,
        DayPickerPart::Outside,
        DayPickerPart::Focused,
        DayPickerPart::Today,
        DayPickerPart::RangeEnd,
        DayPickerPart::RangeMiddle,
        DayPickerPart::RangeStart,
        DayPickerPart::Selected,
    ];

    /// The part's key in `classNames`, such as `day_button`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Chevron => "chevron",
            Self::Day => "day",
            Self::DayButton => "day_button",
            Self::CaptionLabel => "caption_label",
            Self::Footer => "footer",
            Self::MonthGrid => "month_grid",
            Self::MonthCaption => "month_caption",
            Self::Month => "month",
            Self::Months => "months",
            Self::Nav => "nav",
            Self::ButtonNext => "button_next",
            Self::ButtonPrevious => "button_previous",
            Self::Week => "week",
            Self::Weeks => "weeks",
            Self::Weekday => "weekday",
            Self::Weekdays => "weekdays",
            Self::WeekNumber => "week_number",
            Self::WeekNumberHeader => "week_number_header",
            Self::Disabled => "disabled",
            Self::Hidden => "hidden",
            Self::Outside => "outside",
            Self::Focused => "focused",
            Self::Today => "today",
            Self::RangeEnd => "range_end",
            Self::RangeMiddle => "range_middle",
            Self::RangeStart => "range_start",
            Self::Selected => "selected",
        }
    }

    /// The part's place in `ALL`, which lists the parts in the enum's order.
    fn index(self) -> usize {
        self as usize
    }

    /// The part a `classNames` key names.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.key() == key)
    }
}

/// The class of every part, as react-day-picker's `classNames` holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayPickerClassNames {
    classes: Vec<String>,
}

impl Default for DayPickerClassNames {
    /// react-day-picker's defaults: `rdp-` and the part's key.
    fn default() -> Self {
        let mut classes = Vec::with_capacity(DayPickerPart::ALL.len());
        for part in DayPickerPart::ALL {
            let key = part.key();
            let class = format!("rdp-{key}");
            classes.push(class);
        }
        Self { classes }
    }
}

impl DayPickerClassNames {
    /// The class of `part`.
    pub fn get(&self, part: DayPickerPart) -> &str {
        let index = part.index();
        &self.classes[index]
    }

    /// Gives `part` the class `class`.
    pub fn set(&mut self, part: DayPickerPart, class: impl Into<String>) {
        let index = part.index();
        self.classes[index] = class.into();
    }

    /// The same classes, with `class` for `part`.
    pub fn with(mut self, part: DayPickerPart, class: impl Into<String>) -> Self {
        self.set(part, class);
        self
    }
}
