use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DateRange, DayPickerMode, DaySelection, Matcher};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A range the presets reach from today.
struct RangePreset {
    label: &'static str,
    range_from: fn(CalendarDate) -> DateRange,
}

fn today_only(today: CalendarDate) -> DateRange {
    DateRange::new(today, today)
}

fn yesterday_only(today: CalendarDate) -> DateRange {
    let yesterday = today.add_days(-1);
    DateRange::new(yesterday, yesterday)
}

fn last_seven_days_of(today: CalendarDate) -> DateRange {
    let first = today.add_days(-6);
    DateRange::new(first, today)
}

fn last_thirty_days_of(today: CalendarDate) -> DateRange {
    let first = today.add_days(-29);
    DateRange::new(first, today)
}

fn month_to_date_of(today: CalendarDate) -> DateRange {
    let first = today.start_of_month();
    DateRange::new(first, today)
}

fn last_month_of(today: CalendarDate) -> DateRange {
    let previous_month = today.add_months(-1);
    let first = previous_month.start_of_month();
    let last = previous_month.end_of_month();
    DateRange::new(first, last)
}

fn year_to_date_of(today: CalendarDate) -> DateRange {
    let first = today.start_of_year();
    DateRange::new(first, today)
}

fn last_year_of(today: CalendarDate) -> DateRange {
    let previous_year = today.add_years(-1);
    let first = previous_year.start_of_year();
    let this_year = today.start_of_year();
    let last = this_year.add_days(-1);
    DateRange::new(first, last)
}

const RANGE_PRESETS: [RangePreset; 8] = [
    RangePreset {
        label: "Today",
        range_from: today_only,
    },
    RangePreset {
        label: "Yesterday",
        range_from: yesterday_only,
    },
    RangePreset {
        label: "Last 7 days",
        range_from: last_seven_days_of,
    },
    RangePreset {
        label: "Last 30 days",
        range_from: last_thirty_days_of,
    },
    RangePreset {
        label: "Month to date",
        range_from: month_to_date_of,
    },
    RangePreset {
        label: "Last month",
        range_from: last_month_of,
    },
    RangePreset {
        label: "Year to date",
        range_from: year_to_date_of,
    },
    RangePreset {
        label: "Last year",
        range_from: last_year_of,
    },
];

/// Whether a range selection holds a range.
fn has_range(selection: &DaySelection) -> bool {
    matches!(selection, DaySelection::Range(Some(_)))
}

/// The last day of a range, its first when it has no last.
fn end_of_range(range: DateRange, today: CalendarDate) -> CalendarDate {
    let end = range.to.or(range.from);
    end.unwrap_or(today)
}

/// A month to pick a past range, with presets that span common periods.
#[component]
pub fn CalendarDatePicker21() -> impl IntoView {
    let today = clock_today();
    let month = RwSignal::new(today);
    let range = RwSignal::new(DaySelection::Range(Some(last_seven_days_of(today))));
    let pick_range = move |next: DaySelection| {
        let is_range = has_range(&next);
        if !is_range {
            return;
        }
        range.set(next);
    };
    let presets = move || {
        RANGE_PRESETS
            .iter()
            .map(|preset| {
                let range_from = preset.range_from;
                let apply = move |_: ev::MouseEvent| {
                    let preset_range = range_from(today);
                    let end = end_of_range(preset_range, today);
                    range.set(DaySelection::Range(Some(preset_range)));
                    month.set(end);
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
                    mode=DayPickerMode::Range
                    selected=range
                    on_select=pick_range
                    month=month
                    on_month_change=move |next| month.set(next)
                    class="p-2"
                    disabled=vec![Matcher::After(today)]
                />
            </div>
        </div>
    }
}
