use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::word_roll::WordRoll;

use super::context::{ContextBudget, LEVEL_LABELS, level_of, used_tokens_of};
use super::token_count::TokenCount;

/// The title of a context view, how full it is in words, and its tokens out
/// of the limit.
#[component]
pub fn ContextHeader(
    #[prop(into)] budget: Signal<ContextBudget>,
    #[prop(into)] title_id: String,
    #[prop(into, default = String::from("Context"))] title: String,
) -> impl IntoView {
    let used = Signal::derive(move || budget.with(used_tokens_of));
    let level = Memo::new(move |_| budget.with(level_of));
    let limit = Signal::derive(move || budget.with(|budget| budget.limit));
    let word = Signal::derive(move || level.get().word().to_string());
    let labels: Vec<String> = LEVEL_LABELS
        .iter()
        .map(|label| (*label).to_string())
        .collect();
    let word_class = move || {
        let tone = level.get().tone();
        cn(&["text-xs transition-colors duration-200", tone])
    };
    view! {
        <header class="flex items-start justify-between gap-3">
            <div class="min-w-0">
                <h3 id=title_id class="text-sm font-medium">
                    {title}
                </h3>
                <p class=word_class>
                    <WordRoll text=word labels=labels />
                </p>
            </div>
            <p class="text-[13px] tabular-nums">
                <TokenCount tokens=used class="font-medium" />
                <span class="text-muted-foreground">
                    " of " <TokenCount tokens=limit />
                </span>
            </p>
        </header>
    }
}
