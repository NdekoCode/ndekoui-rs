use dioxus::prelude::*;

use super::search::{MarkedPart, marked_parts_of};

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

#[component]
pub fn MarkedText(text: &'static str, words: Vec<String>) -> Element {
    let parts = marked_parts_of(text, &words);
    rsx! {
        for part in parts {
            {part_of(part)}
        }
    }
}
