use leptos::prelude::*;
use ndekoui_leptos::cn;

const SKELETON: &str = "bg-foreground/[0.06] animate-pulse rounded-md";

/// A light placeholder while content loads, hidden from screen readers.
/// Its other attributes reach the `<div>` through `attr:`.
#[component]
pub fn Skeleton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SKELETON, &caller_classes])
    };
    let content = children.map(|children| children());

    view! {
        <div data-slot="skeleton" aria-hidden="true" class=classes>
            {content}
        </div>
    }
}
