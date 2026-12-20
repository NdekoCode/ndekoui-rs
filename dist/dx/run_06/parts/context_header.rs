use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::motion_word_roll::WordRoll;

use super::context::{ContextBudget, LEVEL_LABELS, level_of, used_tokens_of};
use super::token_count::TokenCount;

/// The title of a context view, how full it is in words, and its tokens out
/// of the limit.
#[component]
pub fn ContextHeader(
    budget: ContextBudget,
    #[props(into)] title_id: String,
    #[props(into, default = String::from("Context"))] title: String,
) -> Element {
    let used = used_tokens_of(&budget);
    let level = level_of(&budget);
    let labels: Vec<String> = LEVEL_LABELS
        .iter()
        .map(|label| (*label).to_string())
        .collect();
    let word_class = cn(&["text-xs transition-colors duration-200", level.tone()]);
    rsx! {
        header { class: "flex items-start justify-between gap-3",
            div { class: "min-w-0",
                h3 { id: title_id, class: "text-sm font-medium", "{title}" }
                p { class: word_class,
                    WordRoll { text: level.word(), labels }
                }
            }
            p { class: "text-[13px] tabular-nums",
                TokenCount { tokens: used, class: "font-medium" }
                span { class: "text-muted-foreground",
                    " of "
                    TokenCount { tokens: budget.limit }
                }
            }
        }
    }
}
