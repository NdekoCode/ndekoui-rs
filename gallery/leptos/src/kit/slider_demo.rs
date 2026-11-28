//! The slider's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::slider::Slider;

/// A volume slider and a range of hour estimates.
#[component]
pub fn SliderDemo() -> impl IntoView {
    let volume_labels = vec!["Volume".to_string()];
    let estimate_labels = vec![
        "Shortest estimate".to_string(),
        "Longest estimate".to_string(),
    ];

    view! {
        <div class="flex w-full max-w-xs flex-col gap-6">
            <div class="flex flex-col gap-3">
                <p class="text-[13px] font-medium">"Volume"</p>
                <Slider default_value=vec![40.0] thumb_labels=volume_labels />
            </div>
            <div class="flex flex-col gap-3">
                <p class="text-[13px] font-medium">"Estimate, in hours"</p>
                <Slider
                    default_value=vec![8.0, 24.0]
                    min=0.0
                    max=40.0
                    thumb_labels=estimate_labels
                />
            </div>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <SliderDemo /> }.into_any()
}
