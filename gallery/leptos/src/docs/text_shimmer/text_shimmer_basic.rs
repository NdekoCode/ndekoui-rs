//! `app/docs/text-shimmer/text-shimmer-basic.tsx` of ndekoui.

use crate::components::core::text_shimmer::TextShimmer;
use leptos::prelude::*;

#[component]
pub fn TextShimmerBasic() -> impl IntoView {
    view! {
    <TextShimmer text="Syncing your changes..." class="text-[13px]" duration=1.0 />
        }
}
