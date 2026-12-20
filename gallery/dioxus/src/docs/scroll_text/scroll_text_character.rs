//! The title of ndekoui's Scroll Text page, as
//! `app/docs/scroll-text/scroll-text-character.tsx` draws it: it lights up
//! one character after the other.

use dioxus::prelude::*;

use crate::components::core::scroll_text::{ScrollText, ScrollTextMode, ScrollTextTag};

#[component]
pub fn ScrollTextCharacter() -> Element {
    rsx! {
        div {
            class: "flex w-full justify-center px-6 py-16",
            ScrollText {
                r#as: ScrollTextTag::H2,
                mode: ScrollTextMode::Character,
                class: "text-foreground max-w-md text-center text-4xl font-semibold text-balance",
                text: "Ship the small version on Friday",
            }
        }
    }
}
