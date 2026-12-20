//! The mark over several lines of ndekoui's Highlighter page, as
//! `app/docs/highlighter/highlighter-multiline.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterTone};

#[component]
pub fn HighlighterMultiline() -> impl IntoView {
    view! {
        <p class="text-foreground max-w-[260px] text-base leading-relaxed">
            "Before you merge, "
            <Highlighter tone=HighlighterTone::Primary duration=1.4>
                "check that every screen still reads well in the dark theme and at the smallest phone width"
            </Highlighter> "."
        </p>
    }
}
