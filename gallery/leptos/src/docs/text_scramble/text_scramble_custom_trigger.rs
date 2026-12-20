//! `app/docs/text-scramble/text-scramble-custom-trigger.tsx` of ndekoui.

use crate::components::core::text_scramble::{TextScramble, TextScrambleAs};
use leptos::prelude::*;

#[component]
pub fn TextScrambleCustomTrigger() -> impl IntoView {
    let is_triggered = RwSignal::new(false);

    view! {
        <a href="#" class="text-muted-foreground hover:text-foreground transition-colors">
            <TextScramble
                text="The Harbor Lane Trio: Morning tide"
                class="text-sm"
                r#as=TextScrambleAs::Span
                speed=0.01
                trigger=is_triggered
                on_hover_start=move |()| is_triggered.set(true)
                on_scramble_complete=move |()| is_triggered.set(false)
            />
        </a>
    }
}
