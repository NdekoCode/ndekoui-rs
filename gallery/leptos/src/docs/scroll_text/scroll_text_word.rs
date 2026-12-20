//! The paragraph of ndekoui's Scroll Text page, as
//! `app/docs/scroll-text/scroll-text-word.tsx` draws it: it lights up one
//! word after the other.

use leptos::prelude::*;

use crate::components::core::scroll_text::ScrollText;

#[component]
pub fn ScrollTextWord() -> impl IntoView {
    view! {
        <div class="flex w-full justify-center px-6 py-16">
            <ScrollText
                class="text-foreground max-w-lg text-2xl font-medium text-balance"
                text="A board should answer one question before lunch: who is waiting on whom. Everything else on the screen is there to help you act on that answer."
            />
        </div>
    }
}
