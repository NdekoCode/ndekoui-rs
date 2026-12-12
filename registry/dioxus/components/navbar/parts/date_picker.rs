use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection};
use ndekoui_dioxus::icons::CalendarIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::calendar::Calendar;
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};

use super::morphing_label::MorphingLabel;

const EMPTY_LABEL: &str = "Date";

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The dash between the two ends of a range, between thin spaces.
const RANGE_DASH: &str = "\u{2009}\u{2013}\u{2009}";

fn short_month_of(date: CalendarDate) -> &'static str {
    let month_index = date.month() - 1;
    SHORT_MONTH_NAMES[month_index as usize]
}

/// `MMM d`: `Nov 20`.
fn month_day_of(date: CalendarDate) -> String {
    format!("{} {}", short_month_of(date), date.day())
}

/// `MMM d, yyyy`: `Nov 20, 2026`.
fn short_date_of(date: CalendarDate) -> String {
    format!("{}, {}", month_day_of(date), date.year())
}

/// The end of a range within one year: the day alone within one month.
fn same_year_end_of(from: CalendarDate, to: CalendarDate) -> String {
    if from.is_same_month(to) {
        return to.day().to_string();
    }
    month_day_of(to)
}

/// The range as `Intl.DateTimeFormat('en-US', { month: 'short', day:
/// 'numeric', year: 'numeric' })` writes it: `Nov 20 – 24, 2026`.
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
    format!("{}{RANGE_DASH}{}, {}", month_day_of(from), end, to.year())
}

/// A button that opens a month to pick a range; its label morphs into the
/// chosen dates.
#[component]
pub fn DatePicker() -> Element {
    let mut range = use_signal(|| DaySelection::Range(None));
    let label = range_label_of(&range.read());
    let button_classes = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&button_classes, "tabular-nums"]);
    rsx! {
        Popover {
            PopoverTrigger { class: trigger_class,
                CalendarIcon { class: "text-muted-foreground" }
                MorphingLabel { value: label.clone(), "{label}" }
            }
            PopoverContent { align: Align::Start, class: "w-auto p-2",
                Calendar {
                    mode: DayPickerMode::Range,
                    selected: range(),
                    on_select: move |next_range| range.set(next_range),
                }
            }
        }
    }
}
