use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};
use ndekoui_leptos::icons::CalendarIcon;
use ndekoui_leptos::use_id;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use super::parts::swap_text::SwapText;
use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::ui::label::Label;
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};

const FIELD: &str = "flex w-full max-w-xs flex-col gap-1.5";

const TRIGGER_LOOK: &str = "group flex cursor-pointer items-center justify-between gap-2 text-left data-popup-open:border-foreground/30";

const EMPTY_LABEL: &str = "Pick a date range";

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const EMPTY_TONE: &str = "text-muted-foreground/75";

const ICON: &str =
    "text-muted-foreground group-hover:text-foreground size-4 shrink-0 transition-colors";

fn trigger_class() -> String {
    let size = ControlSize::Default.class();
    cn(&[CONTROL_RECIPE, size, TRIGGER_LOOK])
}

/// Whether the range has no start yet.
fn is_empty_of(selection: &DaySelection) -> bool {
    let range = selection.range();
    let from = range.and_then(|range| range.from);
    from.is_none()
}

/// `LLL`: `Nov`.
fn short_month_of(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    SHORT_MONTH_NAMES[index as usize]
}

/// A day as date-fns' `LLL dd, y` writes it: `Nov 05, 2026`.
fn day_label_of(date: CalendarDate) -> String {
    let month = short_month_of(date);
    let day = date.day();
    let year = date.year();
    format!("{month} {day:02}, {year}")
}

/// The range picked: its start alone until it has an end.
fn range_label_of(selection: &DaySelection) -> String {
    let Some(range) = selection.range() else {
        return EMPTY_LABEL.to_string();
    };
    let Some(from) = range.from else {
        return EMPTY_LABEL.to_string();
    };
    let from_label = day_label_of(from);
    let Some(to) = range.to else {
        return from_label;
    };
    let to_label = day_label_of(to);
    format!("{from_label} - {to_label}")
}

fn empty_tone_of(is_empty: bool) -> &'static str {
    if is_empty {
        return EMPTY_TONE;
    }
    ""
}

/// A field that opens a month to pick a range; its label swaps to the
/// range picked.
#[component]
pub fn CalendarDatePicker28() -> impl IntoView {
    let id = use_id();
    let today = clock_today();
    let range = RwSignal::new(DaySelection::Range(None));
    let label = Signal::derive(move || range.with(range_label_of));
    let label_tone = Signal::derive(move || {
        let is_empty = range.with(is_empty_of);
        let tone = empty_tone_of(is_empty);
        tone.to_string()
    });
    let trigger = trigger_class();

    view! {
        <div class=FIELD>
            <Label attr:r#for=id.clone()>"Date range picker"</Label>
            <Popover>
                <PopoverTrigger id=id class=trigger>
                    <SwapText text=label class=label_tone />
                    <CalendarIcon class=ICON />
                </PopoverTrigger>
                <PopoverContent class="w-auto p-2" align=Align::Start>
                    <AnimatedCalendar
                        today=today
                        mode=DayPickerMode::Range
                        selected=range
                        on_select=move |next| range.set(next)
                    />
                </PopoverContent>
            </Popover>
        </div>
    }
}
