use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};
use ndekoui_dioxus::slider::SliderChangeReason;

use self::parts::sliding_figure::{Readout, SlidingFigure, readout_after, readout_of, slides_on};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::label::Label;
use crate::components::slider::Slider;

const MIN_CREDITS: f64 = 0.0;
const MAX_CREDITS: f64 = 200.0;
const CREDIT_STEP: f64 = 5.0;
const INITIAL_CREDITS: f64 = 100.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn figure_text(value: f64) -> String {
    value.to_string()
}

fn stepped_readout(current: Readout, step: f64) -> Readout {
    let next_value = current.value + step;
    let credits = next_value.clamp(MIN_CREDITS, MAX_CREDITS);
    readout_after(current, credits, true)
}

/// Monthly credits set by dragging or by minus and plus buttons.
#[component]
pub fn Slider20() -> Element {
    let mut readout = use_signal(|| readout_of(INITIAL_CREDITS));
    let current = readout();
    let is_at_min = current.value == MIN_CREDITS;
    let is_at_max = current.value == MAX_CREDITS;
    let slider_value = vec![current.value];
    let thumb_labels = vec!["Credits a month".to_string()];
    let change_credits = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let next_value = first_value_of(&values);
        let should_slide = slides_on(reason);
        let previous = *readout.peek();
        readout.set(readout_after(previous, next_value, should_slide));
    };
    let decrease_credits =
        move |_| readout.with_mut(|current| *current = stepped_readout(*current, -CREDIT_STEP));
    let increase_credits =
        move |_| readout.with_mut(|current| *current = stepped_readout(*current, CREDIT_STEP));
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { class: "gap-1 tabular-nums",
                span { class: "relative flex", aria_hidden: "true",
                    SlidingFigure { readout: current, class: "flex", text: figure_text }
                }
                span { "credits a month" }
            }
            div { class: "flex items-center gap-4",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    onclick: decrease_credits,
                    disabled: is_at_min,
                    focusable_when_disabled: true,
                    aria_label: "Remove 5 credits",
                    MinusIcon {}
                }
                Slider {
                    class: "grow",
                    value: slider_value,
                    on_value_change_details: change_credits,
                    min: MIN_CREDITS,
                    max: MAX_CREDITS,
                    step: CREDIT_STEP,
                    thumb_labels,
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    onclick: increase_credits,
                    disabled: is_at_max,
                    focusable_when_disabled: true,
                    aria_label: "Add 5 credits",
                    PlusIcon {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
