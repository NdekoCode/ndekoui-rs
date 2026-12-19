use leptos::prelude::*;

use super::search::{MarkedPart, marked_parts_of};

/// A mark keeps the browser's yellow unless its background is set.
const MARK: &str = "rounded-[3px] bg-primary/15 text-inherit";

fn part_of(part: MarkedPart) -> AnyView {
    if part.is_match {
        return view! { <mark class=MARK>{part.text}</mark> }.into_any();
    }
    view! { <span>{part.text}</span> }.into_any()
}

/// The text with each searched word marked, accents and case aside.
#[component]
pub fn MarkedText(text: &'static str, #[prop(into)] words: Signal<Vec<String>>) -> impl IntoView {
    move || {
        let parts = words.with(|words| marked_parts_of(text, words));
        let views = parts.into_iter().map(part_of);
        views.collect_view()
    }
}
