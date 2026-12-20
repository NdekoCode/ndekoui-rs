use dioxus::prelude::*;

use super::search::{MarkedPart, marked_parts_of};

/// A mark keeps the browser's yellow unless its background is set.
const MARK: &str = "rounded-[3px] bg-primary/15 text-inherit";

fn part_of(part: MarkedPart) -> Element {
    if part.is_match {
        return rsx! {
            mark { class: MARK, "{part.text}" }
        };
    }
    rsx! {
        span { "{part.text}" }
    }
}

/// The text with each searched word marked, accents and case aside.
#[component]
pub fn MarkedText(text: &'static str, words: Vec<String>) -> Element {
    let parts = marked_parts_of(text, &words);
    rsx! {
        for part in parts {
            {part_of(part)}
        }
    }
}
