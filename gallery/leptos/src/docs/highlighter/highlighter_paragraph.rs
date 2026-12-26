use leptos::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction};

#[component]
pub fn HighlighterParagraph() -> impl IntoView {
    view! {
        <p class="text-foreground max-w-md text-base leading-relaxed text-pretty">
            "The weekly digest collects " <Highlighter>"every decision made in review"</Highlighter>
            ", so the people who missed the meeting can "
            <Highlighter action=HighlighterAction::Underline delay=0.6>
                "catch up in five minutes"
            </Highlighter> "."
        </p>
    }
}
