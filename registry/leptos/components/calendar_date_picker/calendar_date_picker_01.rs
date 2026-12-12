use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::clock::clock_today;
use super::parts::settling_days::SETTLING_DAYS;
use crate::components::ui::calendar_rac::Calendar;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A React Aria month to choose one day, today chosen at first.
#[component]
pub fn CalendarDatePicker01() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(Some(today));
    let class = cn(&[CARD, SETTLING_DAYS]);

    view! {
        <Calendar
            class=class
            value=date
            on_change=move |next| date.set(Some(next))
            today=today
        />
    }
}
