use dioxus::prelude::*;

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

#[component]
pub fn StreamedWords(
    words: Vec<String>,
    shown: usize,
    #[props(default)] is_streaming: bool,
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
