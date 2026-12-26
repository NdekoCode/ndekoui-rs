use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::data::PHRASES;

const CARET: &str = "absolute start-0 top-[0.14em] h-[0.9em] w-[0.06em] rounded-full bg-current";

fn caret_class_of(is_live: bool) -> &'static str {
    if is_live {
        return "animate-pulse";
    }
    ""
}

fn rest_of(phrase: &str, typed: &str) -> String {
    let typed_length = typed.len();
    let rest = phrase.get(typed_length..);
    let rest = rest.unwrap_or_default();
    rest.to_string()
}

fn candidate_of(candidate: &'static str) -> impl IntoView + use<> {
    view! {
        <span aria-hidden="true" class="invisible col-start-1 row-start-1">
            {candidate}
        </span>
    }
}

#[component]
pub fn TypedPhrase(
    phrase: Signal<&'static str>,
    typed: Signal<String>,
    has_caret: Signal<bool>,
    is_live: Signal<bool>,
) -> impl IntoView {
    let candidates = PHRASES.into_iter().map(candidate_of);
    let candidates = candidates.collect_view();
    let rest = move || {
        let whole = phrase.get();
        let left = typed.with(|written| rest_of(whole, written));
        let has_left = !left.is_empty();
        has_left.then_some(left)
    };
    let caret_class = move || {
        let pulse = caret_class_of(is_live.get());
        cn(&[CARET, pulse])
    };
    view! {
        <span class="text-primary-ink inline-grid text-start">
            {candidates}
            <span aria-hidden="true" class="col-start-1 row-start-1">
                {move || typed.get()}
                <Show when=move || has_caret.get()>
                    <span class="relative inline-block w-0 align-baseline">
                        <span class=caret_class />
                    </span>
                </Show>
                <span class="invisible">{rest}</span>
            </span>
        </span>
    }
}
