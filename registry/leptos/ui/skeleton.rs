use leptos::prelude::*;
use ndekoui_leptos::cn;

const SKELETON: &str = "bg-foreground/[0.06] animate-pulse rounded-md";

/// A light placeholder while content loads, hidden from screen readers.
/// Its other attributes reach the `<div>` through `attr:`.
#[component]
pub fn Skeleton(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Whether screen readers skip it. A placeholder that stands for what
    /// they should hear, as chat-image's for its picture, sets it to false.
    #[prop(into, default = true.into())]
    aria_hidden: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SKELETON, &caller_classes])
    };
    let hidden = move || {
        let is_hidden = aria_hidden.get();
        is_hidden.to_string()
    };
    let content = children.map(|children| children());

    view! {
        <div data-slot="skeleton" aria-hidden=hidden class=classes>
            {content}
        </div>
    }
}
