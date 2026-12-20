#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayPickerPart {
    Root,
    Chevron,
    Day,
    DayButton,
    CaptionLabel,
    Footer,
    MonthGrid,
    MonthCaption,
    Month,
    Months,
    Nav,
    ButtonNext,
    ButtonPrevious,
    Week,
    Weeks,
    Weekday,
    Weekdays,
    WeekNumber,
    WeekNumberHeader,
    Disabled,
    Hidden,
    Outside,
    Focused,
    Today,
    RangeEnd,
    RangeMiddle,
    RangeStart,
    Selected,
}

impl DayPickerPart {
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

    fn index(self) -> usize {
        self as usize
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.key() == key)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayPickerClassNames {
    classes: Vec<String>,
}

impl Default for DayPickerClassNames {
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
    pub fn get(&self, part: DayPickerPart) -> &str {
        let index = part.index();
        &self.classes[index]
    }

    pub fn set(&mut self, part: DayPickerPart, class: impl Into<String>) {
        let index = part.index();
        self.classes[index] = class.into();
    }

    pub fn with(mut self, part: DayPickerPart, class: impl Into<String>) -> Self {
        self.set(part, class);
        self
    }
}
