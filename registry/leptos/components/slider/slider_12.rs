use leptos::prelude::*;
use ndekoui_leptos::number_format::{MeasureUnit, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::slider::SliderChangeReason;

use super::parts::sliding_figure::{
    SlidingFigure, readout_at, readout_of, readouts_after, slides_on, value_of_readout,
};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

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
pub fn Slider12() -> impl IntoView {
    let readouts = RwSignal::new(INITIAL_DISCOUNTS.map(readout_of).to_vec());
    let lowest = Signal::derive(move || readouts.with(|readouts| readout_at(readouts, 0)));
    let highest = Signal::derive(move || readouts.with(|readouts| readout_at(readouts, 1)));
    let discounts = Signal::derive(move || {
        let current = readouts.get();
        current.iter().map(value_of_readout).collect::<Vec<f64>>()
    });
    let thumb_labels = vec![
        "Lowest discount".to_string(),
        "Highest discount".to_string(),
    ];
    let change_discounts = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let should_slide = slides_on(reason);
        readouts.update(|current| *current = readouts_after(current, &values, should_slide));
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <div class="flex items-center justify-between gap-2">
                <Label>"Discount range"</Label>
                <span class="text-[13px] font-medium tabular-nums" aria-hidden="true">
                    <span class="relative inline-flex">
                        <SlidingFigure readout=lowest class=FIGURE text=percent_text />
                    </span>
                    " to "
                    <span class="relative inline-flex">
                        <SlidingFigure readout=highest class=FIGURE text=percent_text />
                    </span>
                </span>
            </div>
            <Slider
                value=discounts
                on_value_change_details=change_discounts
                format=PERCENT
                thumb_labels=thumb_labels
            />
        </div>
    }
}
