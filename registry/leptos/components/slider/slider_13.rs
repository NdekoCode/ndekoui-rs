use leptos::prelude::*;
use ndekoui_leptos::icons::{Volume2Icon, VolumeXIcon};
use ndekoui_leptos::slider::SliderChangeReason;

use super::parts::sliding_figure::{SlidingFigure, readout_after, readout_of, slides_on};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const INITIAL_VOLUME: f64 = 25.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn figure_text(value: f64) -> String {
    value.to_string()
}

/// A volume track between a muted and a loud speaker.
#[component]
pub fn Slider13() -> impl IntoView {
    let readout = RwSignal::new(readout_of(INITIAL_VOLUME));
    let slider_value = Signal::derive(move || vec![readout.get().value]);
    let thumb_labels = vec!["Volume".to_string()];
    let change_volume = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let next_value = first_value_of(&values);
        let should_slide = slides_on(reason);
        readout.update(|current| *current = readout_after(*current, next_value, should_slide));
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <div class="flex items-center justify-between gap-2">
                <Label>"Volume"</Label>
                <span
                    class="relative flex text-[13px] font-medium tabular-nums"
                    aria-hidden="true"
                >
                    <SlidingFigure readout=readout class="flex" text=figure_text />
                </span>
            </div>
            <div class="flex items-center gap-2">
                <VolumeXIcon class="text-muted-foreground size-4 shrink-0" />
                <Slider
                    value=slider_value
                    on_value_change_details=change_volume
                    thumb_labels=thumb_labels
                />
                <Volume2Icon class="text-muted-foreground size-4 shrink-0" />
            </div>
        </div>
    }
}
