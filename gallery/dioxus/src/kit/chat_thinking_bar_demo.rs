use dioxus::prelude::*;

use crate::components::ui::chat_thinking_bar::ThinkingBar;

#[component]
pub fn ThinkingBarDemo() -> Element {
    rsx! {
        ThinkingBar { class: "max-w-xs", text: "Reading the changelog" }
    }
}

pub fn render() -> Element {
    rsx! {
        ThinkingBarDemo {}
    }
}
