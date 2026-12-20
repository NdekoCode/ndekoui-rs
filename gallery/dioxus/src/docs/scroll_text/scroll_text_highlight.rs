//! The highlighted sentence of ndekoui's Scroll Text page, as
//! `app/docs/scroll-text/scroll-text-highlight.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::scroll_text::{ScrollText, ScrollTextMode, ScrollTextTag};

#[component]
pub fn ScrollTextHighlight() -> Element {
    rsx! {
        div {
            class: "flex w-full justify-center px-6 py-16",
            p {
                class: "text-muted-foreground max-w-lg text-xl leading-relaxed",
                "Most handoffs stall for the same reason. "
                ScrollText {
                    r#as: ScrollTextTag::Span,
                    mode: ScrollTextMode::Highlight,
                    class: "text-foreground",
                    text: "The next person never learns that the work is ready for them.",
                }
                " A status that changes on its own closes that gap."
            }
        }
    }
}
