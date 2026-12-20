use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::lib::words::noun_of;

use super::search::{MarkedPart, SearchResult, marked_parts_of, search_of, words_of};

/// A mark keeps the browser's yellow unless its background is set.
const MARK: &str = "bg-primary/15 text-foreground rounded-[3px]";

const CLEAR: &str =
    "text-primary-ink rounded-sm text-xs font-medium underline-offset-4 hover:underline";

const RESULT: &str = "hover:bg-foreground/[0.04] flex flex-col gap-0.5 rounded-lg px-2 py-2 text-start transition-colors duration-100";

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

/// The text with each searched word marked.
#[component]
fn Marked(text: String, words: Vec<String>) -> Element {
    let parts = marked_parts_of(&text, &words);
    rsx! {
        for part in parts {
            {part_of(part)}
        }
    }
}

fn href_of(result: &SearchResult) -> String {
    let entry = &result.entry;
    let page_id = entry.page_id.id();
    let Some(heading_id) = entry.heading_id else {
        return format!("#{page_id}");
    };
    format!("#{page_id}-{heading_id}")
}

fn result_row_of(
    index: usize,
    result: SearchResult,
    words: &[String],
    pressed: Option<&'static str>,
    on_open: EventHandler<SearchResult>,
) -> Element {
    let href = href_of(&result);
    let control = format!("result-{index}");
    let is_pressed = pressed == Some(control.as_str());
    let pressed_look = pressed_quiet_of(is_pressed);
    let class = cn(&[RESULT, FOCUS_RING, pressed_look]);
    let title = result.entry.title.to_string();
    let crumb = result.entry.crumb.clone();
    let snippet = result.snippet.clone();
    let title_words = words.to_vec();
    let snippet_words = words.to_vec();
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open.call(result.clone());
    };
    rsx! {
        li { key: "{href}",
            a { href: href.clone(), onclick: open, class,
                span { class: "text-[13px] leading-5 font-medium",
                    Marked { text: title, words: title_words }
                }
                span { class: "text-muted-foreground text-xs", "{crumb}" }
                span { class: "text-muted-foreground text-xs leading-5 text-pretty",
                    Marked { text: snippet, words: snippet_words }
                }
            }
        }
    }
}

/// The pages and sections that hold every typed word, best first, each with the words marked in
/// its title and in a snippet of its text.
#[component]
pub fn SearchResults(
    query: String,
    pressed: Option<&'static str>,
    on_open: EventHandler<SearchResult>,
    on_clear: EventHandler<()>,
) -> Element {
    let words = words_of(&query);
    let results = search_of(&query);
    let has_results = !results.is_empty();
    let has_words = !words.is_empty();
    let count = results.len();
    let noun = noun_of(count, "result", None);
    if !has_words {
        return rsx! {};
    }
    if !has_results {
        let typed = query.trim();
        let class = cn(&[CLEAR, FOCUS_RING]);
        return rsx! {
            div { class: "flex flex-col items-start gap-2",
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "No page holds “{typed}”."
                }
                button {
                    r#type: "button",
                    onclick: move |_| on_clear.call(()),
                    class,
                    "Clear the search"
                }
            }
        };
    }
    rsx! {
        div { class: "flex flex-col gap-1.5",
            p { class: "text-muted-foreground flex items-baseline gap-1 px-2 text-xs",
                MotionNumber { value: count as f64 }
                "{noun}"
            }
            ul { aria_label: "Search results", class: "flex flex-col",
                for (index, result) in results.into_iter().enumerate() {
                    {result_row_of(index, result, &words, pressed, on_open)}
                }
            }
        }
    }
}
