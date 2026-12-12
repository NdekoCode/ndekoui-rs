use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection, Matcher, label_weekday};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::scroll_area::ScrollArea;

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
pub fn CalendarDatePicker19() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));
    let time = RwSignal::new(None::<&'static str>);
    let pick_day = move |next: DaySelection| {
        let day = day_of(&next);
        let Some(day) = day else {
            return;
        };
        date.set(DaySelection::Single(Some(day)));
        time.set(None);
    };
    let heading = move || {
        let picked = date.with(day_of);
        let day = picked.unwrap_or(today);
        day_heading(day)
    };
    let slots = move || {
        TIME_SLOTS
            .iter()
            .map(|slot| {
                let slot_time = slot.time;
                let is_unavailable = !slot.is_available;
                let variant = Signal::derive(move || {
                    let is_picked = time.get() == Some(slot_time);
                    slot_variant_of(is_picked)
                });
                let pick_time = move |_: ev::MouseEvent| time.set(Some(slot_time));
                view! {
                    <Button
                        variant=variant
                        size=ButtonSize::Sm
                        class="w-full tabular-nums"
                        on_click=pick_time
                        disabled=is_unavailable
                    >
                        {slot_time}
                    </Button>
                }
            })
            .collect_view()
    };

    view! {
        <div class=CARD>
            <div class="flex max-sm:flex-col">
                <AnimatedCalendar
                    today=today
                    mode=DayPickerMode::Single
                    selected=date
                    on_select=pick_day
                    class="p-2 sm:pe-5"
                    disabled=vec![Matcher::Before(today)]
                />
                <div class="relative w-full max-sm:h-48 sm:w-40">
                    <div class="max-sm:hairline-t border-border absolute inset-0 py-4">
                        <ScrollArea class="sm:hairline-l border-border h-full">
                            <div class="flex flex-col gap-3">
                                <p class="flex h-5 shrink-0 items-center px-5 text-sm font-medium">
                                    {heading}
                                </p>
                                <div class="grid gap-1.5 px-5 max-sm:grid-cols-2">{slots}</div>
                            </div>
                        </ScrollArea>
                    </div>
                </div>
            </div>
        </div>
    }
}
