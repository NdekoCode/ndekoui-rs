use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{MeasureUnit, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::slider::SliderChangeReason;

use self::parts::sliding_figure::{
    SlidingFigure, readout_at, readout_of, readouts_after, slides_on, value_of_readout,
};
use crate::components::label::Label;
use crate::components::slider::Slider;

const INITIAL_DISCOUNTS: [f64; 2] = [25.0, 75.0];

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Unit(MeasureUnit::Percent),
    ..NumberFormatOptions::new()
};

const FIGURE: &str = "inline-flex";

fn percent_text(value: f64) -> String {
    format!("{value}%")
}

/// A range whose two ends are written beside the label.
#[component]
pub fn Slider12() -> Element {
    let mut readouts = use_signal(|| INITIAL_DISCOUNTS.map(readout_of).to_vec());
    let current = readouts();
    let lowest = readout_at(&current, 0);
    let highest = readout_at(&current, 1);
    let discounts: Vec<f64> = current.iter().map(value_of_readout).collect();
    let thumb_labels = vec![
        "Lowest discount".to_string(),
        "Highest discount".to_string(),
    ];
    let change_discounts = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let should_slide = slides_on(reason);
        let previous = readouts.peek().clone();
        readouts.set(readouts_after(&previous, &values, should_slide));
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            div { class: "flex items-center justify-between gap-2",
                Label { "Discount range" }
                span {
                    class: "text-[13px] font-medium tabular-nums",
                    aria_hidden: "true",
                    span { class: "relative inline-flex",
                        SlidingFigure {
                            readout: lowest,
                            class: FIGURE,
                            text: percent_text,
                        }
                    }
                    " to "
                    span { class: "relative inline-flex",
                        SlidingFigure {
                            readout: highest,
                            class: FIGURE,
                            text: percent_text,
                        }
                    }
                }
            }
            Slider {
                value: discounts,
                on_value_change_details: change_discounts,
                format: PERCENT,
                thumb_labels,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
