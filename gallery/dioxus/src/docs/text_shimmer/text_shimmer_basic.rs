use crate::components::core::text_shimmer::TextShimmer;
use dioxus::prelude::*;

#[component]
pub fn TextShimmerBasic() -> Element {
    rsx! {
        TextShimmer {
            text: "Syncing your changes...",
            class: "text-[13px]",
            duration: 1.0,
        }
    }
}
