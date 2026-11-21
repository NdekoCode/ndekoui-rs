//! The demo of `chat-scroll-button`, as `app/kit/_demos/chat-demos.tsx`
//! draws it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_scroll_button::ScrollButton;

const HISTORY: [&str; 10] = [
    "Kickoff notes are in Docs",
    "Pricing copy is ready for review",
    "Can someone check the hero on mobile?",
    "Looks fine on my phone",
    "The changelog layout is merged",
    "Docs search ships tomorrow",
    "Design review moved to Thursday",
    "I added the beta workspaces to the list",
    "Launch plan is attached to the project",
    "Last call for feedback on the pricing page",
];

const LINE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] w-fit max-w-[85%] rounded-xl px-3 py-1.5 text-[13px]";

/// A short history that scrolls, with the button over its bottom edge.
#[component]
pub fn ScrollButtonDemo() -> Element {
    rsx! {
        ChatContainerRoot { class: "hairline-ring ring-border h-56 w-full max-w-xs rounded-lg",
            ChatContainerContent { class: "gap-2 p-3",
                for line in HISTORY {
                    p { key: "{line}", class: LINE, "{line}" }
                }
            }
            div { class: "pointer-events-none absolute inset-x-0 bottom-3 flex justify-center",
                ScrollButton { wrapper_class: "pointer-events-auto" }
            }
        }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        ScrollButtonDemo {}
    }
}
