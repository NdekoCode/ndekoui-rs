use dioxus::prelude::*;
use ndekoui_dioxus::slider::SliderChangeReason;

use self::parts::sliding_figure::{SlidingFigure, readout_after, readout_of, slides_on};
use crate::components::label::Label;
use crate::components::slider::Slider;

const INITIAL_CONTRAST: f64 = 25.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn figure_text(value: f64) -> String {
    value.to_string()
}

/// The value beside the label, rolling when it steps.
#[component]
pub fn Slider08() -> Element {
    let mut readout = use_signal(|| readout_of(INITIAL_CONTRAST));
    let current = readout();
    let slider_value = vec![current.value];
    let thumb_labels = vec!["Contrast".to_string()];
    let change_contrast = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let next_value = first_value_of(&values);
        let should_slide = slides_on(reason);
        let previous = *readout.peek();
        readout.set(readout_after(previous, next_value, should_slide));
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            div { class: "flex items-center justify-between gap-2",
                Label { "Contrast" }
                span {
                    class: "relative flex text-[13px] font-medium tabular-nums",
                    aria_hidden: "true",
                    SlidingFigure { readout: current, class: "flex", text: figure_text }
                }
            }
            Slider {
                value: slider_value,
                on_value_change_details: change_contrast,
                thumb_labels,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
