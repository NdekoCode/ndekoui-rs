use leptos::prelude::*;

use crate::components::ui::chat_prompt_suggestion::PromptSuggestion;

const SUGGESTIONS: [&str; 3] = ["Summarise this thread", "Draft a reply", "List open tasks"];

const SEARCH_SUGGESTIONS: [&str; 2] = [
    "Draft the release notes for 2.4",
    "Compare this release with 2.3",
];

const SEARCH_TERM: &str = "release";

#[component]
pub fn PromptSuggestionDemo() -> impl IntoView {
    let pills = SUGGESTIONS.iter();
    let pills = pills.map(|suggestion| view! { <PromptSuggestion text=*suggestion /> });
    let pills = pills.collect_view();
    let rows = SEARCH_SUGGESTIONS.iter();
    let rows = rows.map(|suggestion| {
        view! { <PromptSuggestion highlight=SEARCH_TERM text=*suggestion /> }
    });
    let rows = rows.collect_view();

    view! {
        <div class="flex w-full max-w-xs flex-col gap-4">
            <div class="flex flex-wrap gap-2">{pills}</div>
            <div class="flex flex-col">{rows}</div>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <PromptSuggestionDemo /> }.into_any()
}
