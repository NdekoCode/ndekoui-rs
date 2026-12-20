//! `app/docs/text-shimmer/text-shimmer-color.tsx` of ndekoui.

use crate::components::core::text_shimmer::TextShimmer;
use leptos::prelude::*;

#[component]
pub fn TextShimmerColor() -> impl IntoView {
    view! {
    <TextShimmer text="Hi, how are you?" duration=1.2 class="text-xl font-medium [--base-color:var(--info-foreground)] [--base-gradient-color:color-mix(in_oklab,var(--info)_30%,white)] dark:[--base-color:var(--info-foreground)] dark:[--base-gradient-color:color-mix(in_oklab,var(--info-foreground)_40%,white)]" />
        }
}
