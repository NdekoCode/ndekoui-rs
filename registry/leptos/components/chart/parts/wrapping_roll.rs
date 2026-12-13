use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::use_word_stream::words_of;
use crate::components::core::word_roll::WordRoll;

/// A sentence that rolls and still wraps on a narrow piece. A `WordRoll` keeps all it holds on one
/// line, so each word gets its own and the line breaks between them.
#[component]
pub fn WrappingRoll(
    #[prop(into)] text: Signal<String>,
    /// The words roll up when it grows and down when it falls.
    #[prop(into, optional)]
    value: MaybeProp<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let words = Memo::new(move |_| text.with(|text| words_of(text)));
    let indices = move || {
        let count = words.with(Vec::len);
        (0..count).collect::<Vec<_>>()
    };
    let word_at = move |index: usize| {
        let word = words.with(|current| current.get(index).cloned());
        word.unwrap_or_default()
    };
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["block", &caller_classes])
    };
    view! {
        <span class=classes>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true" class="flex flex-wrap gap-x-[0.25em]">
                <For each=indices key=|index| *index let:index>
                    <WordRoll text=Signal::derive(move || word_at(index)) value=value />
                </For>
            </span>
        </span>
    }
}
