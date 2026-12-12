use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

const THOUSANDS: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// A count of tokens in thousands, "12.4k", whose digits roll as it
/// changes.
#[component]
pub fn TokenCount(tokens: f64, #[props(into)] class: Option<String>) -> Element {
    let thousands = tokens / 1000.0;
    rsx! {
        MotionNumber {
            value: thousands,
            format: THOUSANDS,
            suffix: "k",
            class,
        }
    }
}
