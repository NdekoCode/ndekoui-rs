use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

use super::weekly_figures::{duration_parts_of, format_duration};

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

/// Hours and minutes roll as two numbers, but a screen reader hears the duration once.
#[component]
pub fn DurationFigure(minutes: u32, class: &'static str) -> Element {
    let parts = duration_parts_of(minutes);
    let hours = f64::from(parts.hours);
    let rest = f64::from(parts.minutes);
    let text = format_duration(minutes);
    let classes = cn(&[
        "inline-flex items-baseline whitespace-nowrap tabular-nums",
        class,
    ]);
    rsx! {
        span { class: classes,
            span { class: "sr-only", "{text}" }
            span { "aria-hidden": "true",
                MotionNumber { value: hours, suffix: "h" }
                " "
                MotionNumber { value: rest, format: TWO_DIGITS, suffix: "m" }
            }
        }
    }
}
