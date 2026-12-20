use dioxus::prelude::*;

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

/// Each word fades in as it mounts, so a streamed line settles word by word with no script per frame.
#[component]
pub fn StreamedWords(
    words: Vec<String>,
    /// How many of the words have arrived.
    shown: usize,
    /// Draws a caret after the last word while more are coming.
    #[props(default)]
    is_streaming: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let count = shown.min(words.len());
    let visible = &words[..count];
    rsx! {
        span { class,
            for (index, word) in visible.iter().enumerate() {
                span { key: "{index}", class: ARRIVING_WORD, "{word} " }
            }
            if is_streaming {
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/50 inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]",
                }
            }
        }
    }
}
