use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection};
use ndekoui_dioxus::icons::CalendarIcon;
use ndekoui_dioxus::use_id;

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use crate::components::input::Input;
use crate::components::label::Label;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DATE_INPUT: &str = "peer appearance-none ps-8 tabular-nums [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none";

const ICON_SLOT: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50";

/// The day a single selection holds.
fn day_of(selection: &DaySelection) -> Option<CalendarDate> {
    match selection {
        DaySelection::Single(day) => *day,
        _ => None,
    }
}

/// A month to pick one day and a date field, each following the other.
#[component]
pub fn CalendarDatePicker16() -> Element {
    let id = use_id();
    let today = use_hook(clock_today);
    let mut month = use_signal(|| today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));
    let mut input_value = use_signal(|| today.iso_string());
    let select_day = move |next: DaySelection| {
        let day = day_of(&next);
        let Some(day) = day else {
            input_value.set(String::new());
            date.set(DaySelection::Single(None));
            return;
        };
        date.set(DaySelection::Single(Some(day)));
        month.set(day);
        input_value.set(day.iso_string());
    };
    let type_date = move |value: String| {
        let typed = CalendarDate::parse_iso(&value);
        input_value.set(value);
        let Some(typed) = typed else {
            date.set(DaySelection::Single(None));
            return;
        };
        date.set(DaySelection::Single(Some(typed)));
        month.set(typed);
    };

    rsx! {
        div { class: CARD,
            AnimatedCalendar {
                today,
                mode: DayPickerMode::Single,
                class: "p-2",
                selected: date(),
                on_select: select_day,
                month: month(),
                on_month_change: move |next| month.set(next),
            }
            div { class: "flex items-center gap-3 px-3 pt-1 pb-3",
                Label { r#for: "{id}", class: "text-xs", "Enter date" }
                div { class: "relative grow",
                    Input {
                        id: id.clone(),
                        r#type: "date",
                        value: input_value(),
                        on_value_change: type_date,
                        class: DATE_INPUT,
                    }
                    span { class: ICON_SLOT,
                        CalendarIcon { class: "size-4" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
