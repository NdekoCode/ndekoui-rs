use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection};
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::calendar::Calendar;
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};

use super::morphing_label::MorphingLabel;

const EMPTY_LABEL: &str = "Date";

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const RANGE_DASH: &str = "\u{2009}\u{2013}\u{2009}";

fn short_month_of(date: CalendarDate) -> &'static str {
    let month_index = date.month() - 1;
    SHORT_MONTH_NAMES[month_index as usize]
}

fn month_day_of(date: CalendarDate) -> String {
    format!("{} {}", short_month_of(date), date.day())
}

fn short_date_of(date: CalendarDate) -> String {
    format!("{}, {}", month_day_of(date), date.year())
}

fn same_year_end_of(from: CalendarDate, to: CalendarDate) -> String {
    if from.is_same_month(to) {
        return to.day().to_string();
    }
    month_day_of(to)
}

fn range_label_of(selection: &DaySelection) -> String {
    let Some(range) = selection.range() else {
        return EMPTY_LABEL.to_string();
    };
    let Some(from) = range.from else {
        return EMPTY_LABEL.to_string();
    };
    let Some(to) = range.to else {
        return short_date_of(from);
    };
    if from == to {
        return short_date_of(from);
    }
    if from.year() != to.year() {
        return format!("{}{RANGE_DASH}{}", short_date_of(from), short_date_of(to));
    }
    let end = same_year_end_of(from, to);
    format!("{}{RANGE_DASH}{end}, {}", month_day_of(from), to.year())
}

pub struct DatePicker {
    key: Key,
}

component!(DatePicker);
ndekoui_gpui::default_new!(DatePicker);

#[allow(dead_code)]
impl DatePicker {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let range = use_signal(window, cx, || DaySelection::Range(None));
        let label = range_label_of(&range.read());
        let button_looks = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let trigger_look = cn([button_looks, Look::new().tabular()]);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .child(
                        CalendarIcon::new().look(Look::new().text_color(theme().muted_foreground)),
                    )
                    .child(
                        MorphingLabel::new()
                            .value(label.clone())
                            .content(move || label.clone()),
                    ),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_auto().p_2())
                    .align(Align::Start)
                    .child(
                        Calendar::new()
                            .mode(DayPickerMode::Range)
                            .selected(range())
                            .on_select(move |next_range| range.set(next_range)),
                    ),
            )
    }
}
