//! `app/docs/text-shimmer-wave/text-shimmer-wave-color.tsx` of ndekoui.

use crate::components::core::text_shimmer_wave::TextShimmerWave;
use dioxus::prelude::*;

#[component]
pub fn TextShimmerWaveColor() -> Element {
    rsx! {
        TextShimmerWave {
            text: "Creating the perfect dish...",
            class: "[--base-color:var(--info-foreground)] [--base-gradient-color:var(--info)] dark:[--base-color:var(--info-foreground)] dark:[--base-gradient-color:var(--info)]",
            duration: 1.0,
            spread: 1.0,
            z_distance: 1.0,
            scale_distance: 1.1,
            rotate_y_distance: 20.0,
        }
    }
}
