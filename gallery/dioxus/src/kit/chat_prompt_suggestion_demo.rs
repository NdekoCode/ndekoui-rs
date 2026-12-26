use dioxus::prelude::*;

use crate::components::ui::chat_prompt_suggestion::PromptSuggestion;

const SUGGESTIONS: [&str; 3] = ["Summarise this thread", "Draft a reply", "List open tasks"];

const SEARCH_SUGGESTIONS: [&str; 2] = [
    "Draft the release notes for 2.4",
    "Compare this release with 2.3",
];

const SEARCH_TERM: &str = "release";

#[component]
pub fn PromptSuggestionDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-4",
            div { class: "flex flex-wrap gap-2",
                for suggestion in SUGGESTIONS {
                    PromptSuggestion { key: "{suggestion}", text: suggestion }
                }
            }
            div { class: "flex flex-col",
                for suggestion in SEARCH_SUGGESTIONS {
                    PromptSuggestion {
                        key: "{suggestion}",
                        highlight: SEARCH_TERM,
                        text: suggestion,
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        PromptSuggestionDemo {}
    }
}
