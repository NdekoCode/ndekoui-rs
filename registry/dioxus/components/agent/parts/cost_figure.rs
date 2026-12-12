#![allow(dead_code, reason = "each item uses only some of the cost pieces")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

/// Matches `format_cost`: three decimals under a dollar, two above.
pub fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

/// A cost in dollars whose digits roll when it changes.
#[component]
pub fn CostFigure(usd: f64, #[props(into)] class: Option<String>) -> Element {
    let format = cost_format_of(usd);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["tabular-nums", &caller_classes]);
    rsx! {
        MotionNumber { value: usd, format, class: classes }
    }
}
