//! The demo of chat-feedback-bar, as `app/kit/_demos/chat-demos.tsx` draws
//! it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::chat_feedback_bar::FeedbackBar;

/// The bar with its default question and thanks.
#[component]
pub fn FeedbackBarDemo() -> impl IntoView {
    view! { <FeedbackBar /> }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <FeedbackBarDemo /> }.into_any()
}
