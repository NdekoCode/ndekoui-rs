use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection, Matcher, label_weekday};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::scroll_area::ScrollArea;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A time of the day and whether it can still be booked.
struct TimeSlot {
    time: &'static str,
    is_available: bool,
}

const TIME_SLOTS: [TimeSlot; 18] = [
    TimeSlot {
        time: "09:00",
        is_available: false,
    },
    TimeSlot {
        time: "09:30",
        is_available: false,
    },
    TimeSlot {
        time: "10:00",
        is_available: true,
    },
    TimeSlot {
        time: "10:30",
        is_available: true,
    },
    TimeSlot {
        time: "11:00",
        is_available: true,
    },
    TimeSlot {
        time: "11:30",
        is_available: true,
    },
    TimeSlot {
        time: "12:00",
        is_available: false,
    },
    TimeSlot {
        time: "12:30",
        is_available: true,
    },
    TimeSlot {
        time: "13:00",
        is_available: true,
    },
    TimeSlot {
        time: "13:30",
        is_available: true,
    },
    TimeSlot {
        time: "14:00",
        is_available: true,
    },
    TimeSlot {
        time: "14:30",
        is_available: false,
    },
    TimeSlot {
        time: "15:00",
        is_available: false,
    },
    TimeSlot {
        time: "15:30",
        is_available: true,
    },
    TimeSlot {
        time: "16:00",
        is_available: true,
    },
    TimeSlot {
        time: "16:30",
        is_available: true,
    },
    TimeSlot {
        time: "17:00",
        is_available: true,
    },
    TimeSlot {
        time: "17:30",
        is_available: true,
    },
];

fn slot_variant_of(is_picked: bool) -> ButtonVariant {
    if is_picked {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

/// The day a single selection holds.
fn day_of(selection: &DaySelection) -> Option<CalendarDate> {
    match selection {
        DaySelection::Single(day) => *day,
        _ => None,
    }
}

/// `Sunday, 13`, as date-fns formats `EEEE, d`.
fn day_heading(date: CalendarDate) -> String {
    let weekday = label_weekday(date);
    let day = date.day();
    format!("{weekday}, {day}")
}

/// A month to pick a day from today on, beside the times that day can be
/// booked.
#[component]
pub fn CalendarDatePicker19() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));
    let mut time = use_signal(|| None::<&'static str>);
    let pick_day = move |next: DaySelection| {
        let day = day_of(&next);
        let Some(day) = day else {
            return;
        };
        date.set(DaySelection::Single(Some(day)));
        time.set(None);
    };
    let picked = date.with(day_of);
    let shown_day = picked.unwrap_or(today);
    let heading = day_heading(shown_day);
    let picked_time = time();
    let slots = TIME_SLOTS.iter().map(move |slot| {
        let slot_time = slot.time;
        let is_unavailable = !slot.is_available;
        let is_picked = picked_time == Some(slot_time);
        let variant = slot_variant_of(is_picked);
        rsx! {
            Button {
                key: "{slot_time}",
                variant,
                size: ButtonSize::Sm,
                class: "w-full tabular-nums",
                onclick: move |_| time.set(Some(slot_time)),
                disabled: is_unavailable,
                "{slot_time}"
            }
        }
    });

    rsx! {
        div { class: CARD,
            div { class: "flex max-sm:flex-col",
                AnimatedCalendar {
                    today,
                    mode: DayPickerMode::Single,
                    selected: date(),
                    on_select: pick_day,
                    class: "p-2 sm:pe-5",
                    disabled: vec![Matcher::Before(today)],
                }
                div { class: "relative w-full max-sm:h-48 sm:w-40",
                    div { class: "max-sm:hairline-t border-border absolute inset-0 py-4",
                        ScrollArea { class: "sm:hairline-l border-border h-full",
                            div { class: "flex flex-col gap-3",
                                p { class: "flex h-5 shrink-0 items-center px-5 text-sm font-medium",
                                    "{heading}"
                                }
                                div { class: "grid gap-1.5 px-5 max-sm:grid-cols-2",
                                    {slots}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
