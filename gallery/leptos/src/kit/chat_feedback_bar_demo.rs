use leptos::prelude::*;

use crate::components::ui::chat_feedback_bar::FeedbackBar;

#[component]
pub fn FeedbackBarDemo() -> impl IntoView {
    view! { <FeedbackBar /> }
}

pub fn render() -> AnyView {
    view! { <FeedbackBarDemo /> }.into_any()
}
