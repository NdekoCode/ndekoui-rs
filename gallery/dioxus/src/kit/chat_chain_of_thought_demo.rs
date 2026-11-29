//! The demo of `chat-chain-of-thought`, as `app/kit/_demos/chat-demos.tsx`
//! draws it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileTextIcon, PencilIcon, SearchIcon};

use crate::components::ui::chat_chain_of_thought::{
    ChainOfThought, ChainOfThoughtContent, ChainOfThoughtItem, ChainOfThoughtStep,
    ChainOfThoughtTrigger,
};

/// Three steps of reading the docs, the first one open.
#[component]
pub fn ChainOfThoughtDemo() -> Element {
    rsx! {
        ChainOfThought { class: "w-full max-w-xs",
            ChainOfThoughtStep { default_open: true,
                ChainOfThoughtTrigger {
                    left_icon: rsx! {
                        SearchIcon {}
                    },
                    "Searched the changelog"
                }
                ChainOfThoughtContent {
                    ChainOfThoughtItem { "Found the 2.4 entry, from March 18" }
                    ChainOfThoughtItem { "Three changes touch the public API" }
                }
            }
            ChainOfThoughtStep {
                ChainOfThoughtTrigger {
                    left_icon: rsx! {
                        FileTextIcon {}
                    },
                    "Read the API reference"
                }
                ChainOfThoughtContent {
                    ChainOfThoughtItem { "Pagination still documents the page parameter" }
                }
            }
            ChainOfThoughtStep {
                ChainOfThoughtTrigger {
                    left_icon: rsx! {
                        PencilIcon {}
                    },
                    "Drafted the edits"
                }
                ChainOfThoughtContent {
                    ChainOfThoughtItem { "Two suggestions are ready to review" }
                }
            }
        }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        ChainOfThoughtDemo {}
    }
}
