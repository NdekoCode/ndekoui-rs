//! The demo of `chat-thinking-bar`, as `app/kit/_demos/chat-demos.tsx`
//! draws it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_thinking_bar::ThinkingBar;

/// The assistant reading a changelog.
#[component]
pub fn ThinkingBarDemo() -> Element {
    rsx! {
        ThinkingBar { class: "max-w-xs", text: "Reading the changelog" }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        ThinkingBarDemo {}
    }
}
