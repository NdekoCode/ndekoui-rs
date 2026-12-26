use leptos::prelude::*;

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

fn visible_indices(words: Signal<Vec<String>>, shown: Signal<usize>) -> Vec<usize> {
    let length = words.with(Vec::len);
    let count = shown.get().min(length);
    (0..count).collect()
}

fn text_of(word: String) -> Option<String> {
    if word.is_empty() {
        return None;
    }
    Some(word)
}

#[component]
pub fn StreamedWords(
    #[prop(into)] words: Signal<Vec<String>>,
    #[prop(into)] shown: Signal<usize>,
    #[prop(into, optional)] is_streaming: Signal<bool>,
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
    move || {
        let Some(own_class) = class.get() else {
            return view! { <span>{arrived}</span> }.into_any();
        };
        view! { <span class=own_class>{arrived}</span> }.into_any()
    }
}
