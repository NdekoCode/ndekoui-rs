use leptos::prelude::*;

/// The text of the region, or none while the message is empty, so the
/// region holds no text at all, as React draws an empty message.
fn text_of(message: String) -> Option<String> {
    let is_empty = message.is_empty();
    if is_empty {
        return None;
    }
    Some(message)
}

/// A line only screen readers hear: each new `message` is read out once,
/// whole, without moving focus.
#[component]
pub fn LiveRegion(
    /// What screen readers say.
    #[prop(into)]
    message: Signal<String>,
) -> impl IntoView {
    let text = move || text_of(message.get());

    view! {
        <p aria-live="polite" aria-atomic="true" class="sr-only">
            {text}
        </p>
    }
}
