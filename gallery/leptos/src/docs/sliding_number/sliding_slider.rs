//! `app/docs/sliding-number/sliding-slider.tsx` of ndekoui.

use crate::components::core::sliding_number::SlidingNumber;
use leptos::prelude::*;

#[component]
pub fn SlidingNumberWithSlider() -> impl IntoView {
    let value = RwSignal::new(100.0);
    let slide = move |event| {
        let written = event_target_value(&event);
        if let Ok(next) = written.parse::<f64>() {
            value.set(next);
        }
    };

    view! {
        <div class="flex flex-col items-start gap-0">
            <div class="text-muted-foreground flex items-center gap-2 text-[13px]">"Current ARR:"</div>
            <div class="text-foreground inline-flex items-center gap-1 leading-none tabular-nums">
                "$"
                <SlidingNumber value=value />
            </div>
            <input type="range" aria-label="Current ARR" min="500" max="100000" step="50" value="100" prop:value=move || value.get().to_string() on:input=slide class="accent-primary mt-2" />
        </div>
    }
}
