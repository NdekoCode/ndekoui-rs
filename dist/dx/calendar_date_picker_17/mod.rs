use dioxus::prelude::*;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection};
use ndekoui_dioxus::icons::ClockIcon;
use ndekoui_dioxus::use_id;

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use crate::components::input::Input;
use crate::components::label::Label;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TIME_INPUT: &str = "peer appearance-none ps-8 tabular-nums [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none";

const ICON_SLOT: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50";

/// A month to pick one day, with a time field under it.
#[component]
pub fn CalendarDatePicker17() -> Element {
    let id = use_id();
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));

    rsx! {
        div { class: CARD,
            AnimatedCalendar {
                today,
                mode: DayPickerMode::Single,
                class: "p-2",
                selected: date(),
                on_select: move |next| date.set(next),
            }
            div { class: "flex items-center gap-3 px-3 pt-1 pb-3",
                Label { r#for: "{id}", class: "text-xs", "Enter time" }
                div { class: "relative grow",
                    Input {
                        id: id.clone(),
                        r#type: "time",
                        step: "1",
                        default_value: "12:00:00",
                        class: TIME_INPUT,
                    }
                    span { class: ICON_SLOT,
                        ClockIcon { class: "size-4" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
