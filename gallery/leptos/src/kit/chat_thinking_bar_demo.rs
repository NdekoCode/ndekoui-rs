use leptos::prelude::*;

use crate::components::ui::chat_thinking_bar::ThinkingBar;

#[component]
pub fn ThinkingBarDemo() -> impl IntoView {
    view! { <ThinkingBar class="max-w-xs" text="Reading the changelog" /> }
}

pub fn render() -> AnyView {
    view! { <ThinkingBarDemo /> }.into_any()
}
