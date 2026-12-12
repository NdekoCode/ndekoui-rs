use leptos::prelude::*;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};
use ndekoui_leptos::icons::ClockIcon;
use ndekoui_leptos::use_id;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TIME_INPUT: &str = "peer appearance-none ps-8 tabular-nums [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none";

const ICON_SLOT: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50";

/// A month to pick one day, with a time field under it.
#[component]
pub fn CalendarDatePicker17() -> impl IntoView {
    let id = use_id();
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));

    view! {
        <div class=CARD>
            <AnimatedCalendar
                today=today
                mode=DayPickerMode::Single
                class="p-2"
                selected=date
                on_select=move |next| date.set(next)
            />
            <div class="flex items-center gap-3 px-3 pt-1 pb-3">
                <Label attr:r#for=id.clone() class="text-xs">
                    "Enter time"
                </Label>
                <div class="relative grow">
                    <Input
                        id=id
                        attr:r#type="time"
                        attr:step="1"
                        default_value="12:00:00"
                        class=TIME_INPUT
                    />
                    <span class=ICON_SLOT>
                        <ClockIcon class="size-4" />
                    </span>
                </div>
            </div>
        </div>
    }
}
