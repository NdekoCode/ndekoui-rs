use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection, Matcher};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A day the presets reach from today.
struct Preset {
    label: &'static str,
    date_from: fn(CalendarDate) -> CalendarDate,
}

fn same_day(today: CalendarDate) -> CalendarDate {
    today
}

fn day_before(today: CalendarDate) -> CalendarDate {
    today.add_days(-1)
}

fn week_before(today: CalendarDate) -> CalendarDate {
    today.add_days(-7)
}

fn month_before(today: CalendarDate) -> CalendarDate {
    today.add_months(-1)
}

fn year_before(today: CalendarDate) -> CalendarDate {
    today.add_years(-1)
}

const PRESETS: [Preset; 5] = [
    Preset {
        label: "Today",
        date_from: same_day,
    },
    Preset {
        label: "Yesterday",
        date_from: day_before,
    },
    Preset {
        label: "Last week",
        date_from: week_before,
    },
    Preset {
        label: "Last month",
        date_from: month_before,
    },
    Preset {
        label: "Last year",
        date_from: year_before,
    },
];

/// The day a single selection holds.
fn day_of(selection: &DaySelection) -> Option<CalendarDate> {
    match selection {
        DaySelection::Single(day) => *day,
        _ => None,
    }
}

/// A month to pick a past day, with presets that jump to a day before.
#[component]
pub fn CalendarDatePicker20() -> impl IntoView {
    let today = clock_today();
    let month = RwSignal::new(today);
    let date = RwSignal::new(DaySelection::Single(Some(today)));
    let pick_day = move |next: DaySelection| {
        let day = day_of(&next);
        let Some(day) = day else {
            return;
        };
        date.set(DaySelection::Single(Some(day)));
    };
    let presets = move || {
        PRESETS
            .iter()
            .map(|preset| {
                let date_from = preset.date_from;
                let apply = move |_: ev::MouseEvent| {
                    let preset_date = date_from(today);
                    date.set(DaySelection::Single(Some(preset_date)));
                    month.set(preset_date);
                };
                view! {
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        class="w-full justify-start"
                        on_click=apply
                    >
                        {preset.label}
                    </Button>
                }
            })
            .collect_view()
    };

    view! {
        <div class=CARD>
            <div class="flex max-sm:flex-col">
                <div class="max-sm:hairline-t border-border relative py-4 max-sm:order-1 sm:w-32">
                    <div class="sm:hairline-r border-border h-full">
                        <div class="flex flex-col px-2">{presets}</div>
                    </div>
                </div>
                <AnimatedCalendar
                    today=today
                    mode=DayPickerMode::Single
                    selected=date
                    on_select=pick_day
                    month=month
                    on_month_change=move |next| month.set(next)
                    class="p-2"
                    disabled=vec![Matcher::After(today)]
                />
            </div>
        </div>
    }
}
