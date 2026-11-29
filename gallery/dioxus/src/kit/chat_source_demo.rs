//! The demo of `chat-source`, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_source::{Source, SourceContent, SourceTrigger};

/// An answer that cites two pages: one by number, one by name.
#[component]
pub fn SourceDemo() -> Element {
    rsx! {
        p { class: "max-w-xs text-sm leading-relaxed",
            "Workspace tokens now get 120 requests a minute"
            " "
            Source { href: "https://docs.example.com/rate-limits",
                SourceTrigger { label: "1" }
                SourceContent {
                    title: "Rate limits",
                    description: "Requests per minute for each kind of token, and what happens past the limit.",
                }
            }
            " "
            "and pagination moved to cursors"
            " "
            Source { href: "https://changelog.example.com/2-4",
                SourceTrigger { show_mark: true }
                SourceContent {
                    title: "Changelog 2.4",
                    description: "Cursor pagination, a new comment endpoint and higher rate limits.",
                }
            }
        }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        SourceDemo {}
    }
}
