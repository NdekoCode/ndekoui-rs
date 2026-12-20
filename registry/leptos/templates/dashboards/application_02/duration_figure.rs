use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

use super::weekly_figures::{duration_parts_of, format_duration};

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

/// Hours and minutes roll as two numbers, but a screen reader hears the duration once.
#[component]
pub fn DurationFigure(#[prop(into)] minutes: Signal<u32>, class: &'static str) -> impl IntoView {
    let hours = Signal::derive(move || {
        let parts = duration_parts_of(minutes.get());
        f64::from(parts.hours)
    });
    let rest = Signal::derive(move || {
        let parts = duration_parts_of(minutes.get());
        f64::from(parts.minutes)
    });
    let text = move || format_duration(minutes.get());
    let classes = cn(&[
        "inline-flex items-baseline whitespace-nowrap tabular-nums",
        class,
    ]);
    view! {
        <span class=classes>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                <MotionNumber value=hours suffix="h" />
                " "
                <MotionNumber value=rest format=TWO_DIGITS suffix="m" />
            </span>
        </span>
    }
}
