use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_prompt_suggestion::PromptSuggestion;

const SUGGESTIONS: [&str; 3] = ["Summarise this thread", "Draft a reply", "List open tasks"];

const SEARCH_SUGGESTIONS: [&str; 2] = [
    "Draft the release notes for 2.4",
    "Compare this release with 2.3",
];

const SEARCH_TERM: &str = "release";

pub struct PromptSuggestionDemo {
    key: Key,
}

component!(PromptSuggestionDemo);
ndekoui_gpui::default_new!(PromptSuggestionDemo);

#[allow(dead_code)]
impl PromptSuggestionDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PromptSuggestionDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_4())
            .child(
                div().look(Look::new().flex().flex_wrap().gap_2()).children(
                    SUGGESTIONS
                        .into_iter()
                        .map(|suggestion| PromptSuggestion::new().key(suggestion).text(suggestion)),
                ),
            )
            .child(div().look(Look::new().flex().flex_col()).children(
                SEARCH_SUGGESTIONS.into_iter().map(|suggestion| {
                    PromptSuggestion::new()
                        .key(suggestion)
                        .highlight(SEARCH_TERM)
                        .text(suggestion)
                }),
            ))
    }
}
