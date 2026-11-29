//! The demo of `chat-steps`, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::chat_steps::{Steps, StepsContent, StepsItem, StepsTrigger};

/// The three sources the assistant searched, open.
#[component]
pub fn StepsDemo() -> Element {
    rsx! {
        Steps { class: "w-full max-w-xs",
            StepsTrigger {
                left_icon: rsx! {
                    SearchIcon {}
                },
                "Searched 3 sources"
            }
            StepsContent {
                StepsItem { "The API reference, pagination section" }
                StepsItem { "The 2.4 entry of the changelog" }
                StepsItem { "An issue about cursor pagination" }
            }
        }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        StepsDemo {}
    }
}
