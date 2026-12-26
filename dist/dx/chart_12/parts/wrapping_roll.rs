use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::use_word_stream::words_of;
use crate::components::motion_word_roll::WordRoll;

#[component]
pub fn WrappingRoll(
    #[props(into)] text: String,
    value: Option<f64>,
    #[props(into)] class: Option<String>,
) -> Element {
    let words = words_of(&text);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["block", &caller_classes]);
    rsx! {
        span { class: "{classes}",
            span { class: "sr-only", "{text}" }
            span { "aria-hidden": "true", class: "flex flex-wrap gap-x-[0.25em]",
                for (index, word) in words.into_iter().enumerate() {
                    WordRoll { key: "{index}", text: word, value }
                }
            }
        }
    }
}
