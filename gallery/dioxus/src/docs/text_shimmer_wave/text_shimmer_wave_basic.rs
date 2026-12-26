use crate::components::core::text_shimmer_wave::TextShimmerWave;
use dioxus::prelude::*;

#[component]
pub fn TextShimmerWaveBasic() -> Element {
    rsx! {
        TextShimmerWave {
            text: "Syncing your changes...",
            class: "text-[13px]",
            duration: 1.0,
        }
    }
}
