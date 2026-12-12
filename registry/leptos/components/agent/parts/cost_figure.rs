#![allow(dead_code, reason = "each item uses only some of the cost pieces")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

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
pub fn CostFigure(
    #[prop(into)] usd: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let format = Signal::derive(move || cost_format_of(usd.get()));
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["tabular-nums", &caller_classes])
    });
    view! { <MotionNumber value=usd format=format class=classes /> }
}
