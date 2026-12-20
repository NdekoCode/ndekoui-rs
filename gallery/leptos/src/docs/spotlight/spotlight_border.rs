//! The lit border of ndekoui's Spotlight page, as
//! `app/docs/spotlight/spotlight-border.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::spotlight::Spotlight;

#[component]
pub fn SpotlightBorder() -> impl IntoView {
    view! {
        <div class="bg-foreground/10 relative aspect-video h-[200px] overflow-hidden rounded-xl p-px">
            <Spotlight
                class="from-foreground/60 via-foreground/40 to-foreground/20 blur-3xl"
                size=124.0
            />
            <div class="bg-card relative h-full w-full rounded-xl"></div>
        </div>
    }
}
