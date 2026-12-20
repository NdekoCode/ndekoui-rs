use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::PHRASES;

const CARET: &str = "absolute start-0 top-[0.14em] h-[0.9em] w-[0.06em] rounded-full bg-current";

fn caret_class_of(is_live: bool) -> &'static str {
    if is_live {
        return "animate-pulse";
    }
    ""
}

/// What is left of `phrase` once `typed` is written.
fn rest_of(phrase: &str, typed: &str) -> String {
    let typed_length = typed.len();
    let rest = phrase.get(typed_length..);
    let rest = rest.unwrap_or_default();
    rest.to_string()
}

/// Every phrase sits invisible in one grid cell, so the block always has
/// the width and height of the longest one, and the live phrase is laid
/// out whole with the part not typed yet hidden, so its lines break where
/// they will break once it is typed. The caret takes no width.
#[component]
pub fn TypedPhrase(
    phrase: &'static str,
    typed: String,
    has_caret: bool,
    /// The caret only pulses while the hero is on screen.
    is_live: bool,
) -> Element {
    let rest = rest_of(phrase, &typed);
    let pulse = caret_class_of(is_live);
    let caret_class = cn(&[CARET, pulse]);
    rsx! {
        span { class: "text-primary-ink inline-grid text-start",
            for candidate in PHRASES {
                span {
                    key: "{candidate}",
                    "aria-hidden": "true",
                    class: "invisible col-start-1 row-start-1",
                    "{candidate}"
                }
            }
            span { "aria-hidden": "true", class: "col-start-1 row-start-1",
                "{typed}"
                if has_caret {
                    span { class: "relative inline-block w-0 align-baseline",
                        span { class: caret_class }
                    }
                }
                span { class: "invisible", "{rest}" }
            }
        }
    }
}
