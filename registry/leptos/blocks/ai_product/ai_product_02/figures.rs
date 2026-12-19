use leptos::prelude::*;
use ndekoui_leptos::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

use super::data::TODAY;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

/// One figure of the day: its label over its number.
#[component]
fn Figure(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <li class="bg-foreground/[0.03] flex min-w-0 flex-col gap-1 rounded-xl p-4">
            <p class="text-muted-foreground truncate text-[13px]">{label}</p>
            <p class="flex text-2xl font-semibold">{children()}</p>
        </li>
    }
}

/// The day's runs, finished tasks, agents waiting and spend. The counts roll
/// up from zero the first time the page is seen.
#[component]
pub fn Figures(is_rolled: Signal<bool>, waiting: Signal<f64>) -> impl IntoView {
    let runs = Signal::derive(move || shown_of(is_rolled.get(), TODAY.runs));
    let finished = Signal::derive(move || shown_of(is_rolled.get(), TODAY.finished));
    let spent = Signal::derive(move || shown_of(is_rolled.get(), TODAY.spent_usd));

    view! {
        <ul aria-label="Today" class="grid grid-cols-2 gap-3 @3xl:grid-cols-4">
            <Figure label="Runs today">
                <MotionNumber value=runs />
            </Figure>
            <Figure label="Tasks finished">
                <MotionNumber value=finished />
            </Figure>
            <Figure label="Waiting on you">
                <MotionNumber value=waiting />
            </Figure>
            <Figure label="Spent today">
                <MotionNumber value=spent prefix="$" format=MONEY />
            </Figure>
        </ul>
    }
}
