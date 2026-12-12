use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const WEEKS_BACK: i64 = 28;

/// A month to pick one day, four weeks back at first, and a button that
/// picks today.
#[component]
pub fn CalendarDatePicker15() -> impl IntoView {
    let today = clock_today();
    let four_weeks_ago = today.add_days(-WEEKS_BACK);
    let month = RwSignal::new(four_weeks_ago);
    let date = RwSignal::new(DaySelection::Single(Some(four_weeks_ago)));
    let select_today = move |_: ev::MouseEvent| {
        let current = clock_today();
        date.set(DaySelection::Single(Some(current)));
        month.set(current);
    };

    view! {
        <div class=CARD>
            <AnimatedCalendar
                today=today
                mode=DayPickerMode::Single
                selected=date
                on_select=move |next| date.set(next)
                month=month
                on_month_change=move |next| month.set(next)
            />
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="mt-2 mb-1"
                on_click=select_today
            >
                "Today"
            </Button>
        </div>
    }
}
