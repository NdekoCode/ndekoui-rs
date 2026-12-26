use leptos::prelude::*;
use ndekoui_leptos::cn;

const SKELETON: &str = "bg-foreground/[0.06] animate-pulse rounded-md";

#[component]
pub fn Skeleton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = true.into())] aria_hidden: Signal<bool>,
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
