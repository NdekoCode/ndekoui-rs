use leptos::prelude::*;

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

/// The indices of the words that have arrived.
fn visible_indices(words: Signal<Vec<String>>, shown: Signal<usize>) -> Vec<usize> {
    let length = words.with(Vec::len);
    let count = shown.get().min(length);
    (0..count).collect()
}

/// A word as a text, with none for an empty word, which Leptos would write as a space on the server.
fn text_of(word: String) -> Option<String> {
    if word.is_empty() {
        return None;
    }
    Some(word)
}

/// Each word fades in as it mounts, so a streamed line settles word by word with no script per frame.
#[component]
pub fn StreamedWords(
    #[prop(into)] words: Signal<Vec<String>>,
    /// How many of the words have arrived.
    #[prop(into)]
    shown: Signal<usize>,
    /// Draws a caret after the last word while more are coming.
    #[prop(into, optional)]
    is_streaming: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let visible = move || visible_indices(words, shown);
    let word_at = move |index: usize| {
        let word = words.with(|current| current.get(index).cloned());
        word.and_then(text_of)
    };
    let caret = move || {
        is_streaming.get().then(|| {
            view! {
                <span
                    aria-hidden="true"
                    class="bg-foreground/50 inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]"
                />
            }
        })
    };
    let arrived = move || {
        view! {
            <For each=visible key=|index| *index let:index>
                <span class=ARRIVING_WORD>{move || word_at(index)} " "</span>
            </For>
            {caret}
        }
    };
    // No class attribute without a class: React writes none.
    move || {
        let Some(own_class) = class.get() else {
            return view! { <span>{arrived}</span> }.into_any();
        };
        view! { <span class=own_class>{arrived}</span> }.into_any()
    }
}
