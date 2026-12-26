use leptos::prelude::*;

use crate::components::ui::chat_reasoning::{Reasoning, ReasoningContent, ReasoningTrigger};

const REASONING: &str = "The API reference was last edited before 2.4 shipped, so it is probably behind. I will read the 2.4 entry of the changelog first, then the parts of the reference it touches: **pagination**, rate limits and comments.";

#[component]
pub fn ReasoningDemo() -> impl IntoView {
    view! {
        <Reasoning class="w-full max-w-xs" default_open=true>
            <ReasoningTrigger>"Thought for 6 seconds"</ReasoningTrigger>
            <ReasoningContent markdown=REASONING />
        </Reasoning>
    }
}

pub fn render() -> AnyView {
    view! { <ReasoningDemo /> }.into_any()
}
