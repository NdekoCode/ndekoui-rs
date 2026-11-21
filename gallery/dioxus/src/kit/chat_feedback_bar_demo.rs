//! The demo of chat-feedback-bar, as `app/kit/_demos/chat-demos.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_feedback_bar::FeedbackBar;

/// The bar with its default question and thanks.
#[component]
pub fn FeedbackBarDemo() -> Element {
    rsx! {
        FeedbackBar {}
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> Element {
    rsx! {
        FeedbackBarDemo {}
    }
}
