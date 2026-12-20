use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection, format_long_date};
use ndekoui_dioxus::icons::CalendarIcon;
use ndekoui_dioxus::use_id;

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use self::parts::swap_text::SwapText;
use crate::components::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::label::Label;
use crate::components::popover::{Align, Popover, PopoverContent, PopoverTrigger};

const FIELD: &str = "flex w-full max-w-xs flex-col gap-1.5";

const TRIGGER_LOOK: &str = "group flex cursor-pointer items-center justify-between gap-2 text-left data-popup-open:border-foreground/30";

const EMPTY_LABEL: &str = "Pick a date";

const EMPTY_TONE: &str = "text-muted-foreground/75";

const ICON: &str =
    "text-muted-foreground group-hover:text-foreground size-4 shrink-0 transition-colors";

fn trigger_class() -> String {
    let size = ControlSize::Default.class();
    cn(&[CONTROL_RECIPE, size, TRIGGER_LOOK])
}

fn is_empty_of(selection: &DaySelection) -> bool {
    let has_date = matches!(selection, DaySelection::Single(Some(_)));
    !has_date
}

/// The date picked, as date-fns' `PPP` writes it: `November 20th, 2026`.
fn date_label_of(selection: &DaySelection) -> String {
    let DaySelection::Single(Some(date)) = selection else {
        return EMPTY_LABEL.to_string();
    };
    format_long_date(*date)
}

fn empty_tone_of(is_empty: bool) -> &'static str {
    if is_empty {
        return EMPTY_TONE;
    }
    ""
}

/// A field that opens a month to pick one date; its label swaps to the
/// date picked.
#[component]
pub fn CalendarDatePicker27() -> Element {
    let id = use_id();
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(None));
    let label = date.with(date_label_of);
    let is_empty = date.with(is_empty_of);
    let label_tone = empty_tone_of(is_empty);
    let trigger = trigger_class();

    rsx! {
        div { class: FIELD,
            Label { r#for: "{id}", "Date picker" }
            Popover {
                PopoverTrigger { id: id.clone(), class: trigger,
                    SwapText { text: label, class: label_tone }
                    CalendarIcon { class: ICON }
                }
                PopoverContent { class: "w-auto p-2", align: Align::Start,
                    AnimatedCalendar {
                        today,
                        mode: DayPickerMode::Single,
                        selected: date(),
                        on_select: move |next| date.set(next),
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
