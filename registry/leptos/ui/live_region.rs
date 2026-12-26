use leptos::prelude::*;

fn text_of(message: String) -> Option<String> {
    let is_empty = message.is_empty();
    if is_empty {
        return None;
    }
    Some(message)
}

#[component]
pub fn LiveRegion(#[prop(into)] message: Signal<String>) -> impl IntoView {
    let text = move || text_of(message.get());

    view! {
        <p aria-live="polite" aria-atomic="true" class="sr-only">
            {text}
        </p>
    }
}
