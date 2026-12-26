use leptos::prelude::*;

use crate::components::ui::chat_source::{Source, SourceContent, SourceTrigger};

#[component]
pub fn SourceDemo() -> impl IntoView {
    view! {
        <p class="max-w-xs text-sm leading-relaxed">
            "Workspace tokens now get 120 requests a minute" " " <Source href="https://docs.example.com/rate-limits">
                <SourceTrigger label="1" />
                <SourceContent
                    title="Rate limits"
                    description="Requests per minute for each kind of token, and what happens past the limit."
                />
            </Source> " " "and pagination moved to cursors" " "
            <Source href="https://changelog.example.com/2-4">
                <SourceTrigger show_mark=true />
                <SourceContent
                    title="Changelog 2.4"
                    description="Cursor pagination, a new comment endpoint and higher rate limits."
                />
            </Source>
        </p>
    }
}

pub fn render() -> AnyView {
    view! { <SourceDemo /> }.into_any()
}
