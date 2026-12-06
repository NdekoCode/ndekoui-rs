use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::{Slider, SliderThumbValue};

const BUBBLE_LOOK: &str = concat!(
    "mb-2.5 rounded-lg bg-transparent px-2 py-1 text-popover-foreground ",
    "[--bubble-top:var(--popover)] [--bubble-bottom:color-mix(in_oklab,var(--popover),var(--primary)_9%)] ",
    "bg-linear-to-b from-(--bubble-top) to-(--bubble-bottom) hairline-ring ring-border shadow-md shadow-black/6",
);

const STOP_LABELS: [&str; 3] = ["First stop", "Middle stop", "Last stop"];

const INITIAL_STOPS: [f64; 3] = [25.0, 50.0, 100.0];

/// The stop at `index` as the bubble writes it, `25%`.
fn stop_text_of(stops: &[f64], index: usize) -> String {
    let stop = stops.get(index);
    let value = stop.copied().unwrap_or_default();
    format!("{value}%")
}

/// Three thumbs on one track, each carrying its value in a bubble.
#[component]
pub fn Slider14() -> impl IntoView {
    let stops = RwSignal::new(INITIAL_STOPS.to_vec());
    let slider_value = Signal::derive(move || stops.get());
    let thumb_labels: Vec<String> = STOP_LABELS.iter().map(|label| label.to_string()).collect();
    let change_stops = move |values: Vec<f64>| stops.set(values);
    let render_stop = move |index: usize| {
        let text = move || stops.with(|stops| stop_text_of(stops, index));
        view! { <SliderThumbValue class=BUBBLE_LOOK>{text}</SliderThumbValue> }.into_any()
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3 px-3">
            <Label>"Gradient stops"</Label>
            <Slider
                value=slider_value
                on_value_change=change_stops
                thumb_labels=thumb_labels
                thumb_content=render_stop
            />
        </div>
    }
}
