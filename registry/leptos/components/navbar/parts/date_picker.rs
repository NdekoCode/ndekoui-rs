use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};
use ndekoui_leptos::icons::CalendarIcon;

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
    format!("{}{RANGE_DASH}{}, {}", month_day_of(from), end, to.year())
}

#[component]
pub fn DatePicker() -> impl IntoView {
    let range = RwSignal::new(DaySelection::Range(None));
    let label = Signal::derive(move || range.with(range_label_of));
    let select_range = Callback::new(move |next_range: DaySelection| range.set(next_range));
    let button_classes = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&button_classes, "tabular-nums"]);
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class>
                <CalendarIcon class="text-muted-foreground" />
                <MorphingLabel value=label>{label.get_untracked()}</MorphingLabel>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto p-2">
                <Calendar mode=DayPickerMode::Range selected=range on_select=select_range />
            </PopoverContent>
        </Popover>
    }
}
