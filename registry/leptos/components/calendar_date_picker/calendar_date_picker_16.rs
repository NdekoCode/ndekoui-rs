use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};
use ndekoui_leptos::icons::CalendarIcon;
use ndekoui_leptos::use_id;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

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
pub fn CalendarDatePicker16() -> impl IntoView {
    let id = use_id();
    let today = clock_today();
    let month = RwSignal::new(today);
    let date = RwSignal::new(DaySelection::Single(Some(today)));
    let input_value = RwSignal::new(today.iso_string());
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

    view! {
        <div class=CARD>
            <AnimatedCalendar
                today=today
                mode=DayPickerMode::Single
                class="p-2"
                selected=date
                on_select=select_day
                month=month
                on_month_change=move |next| month.set(next)
            />
            <div class="flex items-center gap-3 px-3 pt-1 pb-3">
                <Label attr:r#for=id.clone() class="text-xs">
                    "Enter date"
                </Label>
                <div class="relative grow">
                    <Input
                        id=id
                        attr:r#type="date"
                        value=input_value
                        on_value_change=type_date
                        class=DATE_INPUT
                    />
                    <span class=ICON_SLOT>
                        <CalendarIcon class="size-4" />
                    </span>
                </div>
            </div>
        </div>
    }
}
