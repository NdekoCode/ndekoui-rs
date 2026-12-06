use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::{Slider, SliderThumbValue};

const BUBBLE_LOOK: &str = concat!(
    "mb-2.5 rounded-lg bg-transparent px-2 py-1 text-popover-foreground ",
    "[--bubble-top:var(--popover)] [--bubble-bottom:color-mix(in_oklab,var(--popover),var(--primary)_9%)] ",
    "bg-linear-to-b from-(--bubble-top) to-(--bubble-bottom) hairline-ring ring-border shadow-md shadow-black/6",
);

const INITIAL_STRENGTH: f64 = 50.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

/// A stepped slider whose thumb carries its value in a bubble.
#[component]
pub fn Slider10() -> impl IntoView {
    let strength = RwSignal::new(INITIAL_STRENGTH);
    let slider_value = Signal::derive(move || vec![strength.get()]);
    let thumb_labels = vec!["Noise reduction".to_string()];
    let change_strength = move |values: Vec<f64>| {
        let next_strength = first_value_of(&values);
        strength.set(next_strength);
    };
    let render_strength = move |_index: usize| {
        let text = move || strength.get().to_string();
        view! { <SliderThumbValue class=BUBBLE_LOOK>{text}</SliderThumbValue> }.into_any()
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Noise reduction"</Label>
            <div class="flex flex-col gap-2">
                <span
                    class="text-muted-foreground flex w-full items-center justify-between gap-2 text-xs font-medium"
                    aria-hidden="true"
                >
                    <span>"Low"</span>
                    <span>"High"</span>
                </span>
                <Slider
                    value=slider_value
                    on_value_change=change_strength
                    step=10.0
                    thumb_labels=thumb_labels
                    thumb_content=render_strength
                />
            </div>
        </div>
    }
}
