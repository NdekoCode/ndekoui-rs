use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn FernwickMark(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let caller_classes = move || {
        let caller_class = class.get();
        caller_class.unwrap_or_default()
    };
    view! {
        <svg
            viewBox="0 0 24 24"
            aria-hidden="true"
            class=move || cn(&["size-6 shrink-0", &caller_classes()])
        >
            <rect width="24" height="24" rx="7" class="fill-primary" />
            <path
                d="M8.5 6h7A2.5 2.5 0 0 1 18 8.5v5a2.5 2.5 0 0 1-2.5 2.5H11l-3 2.5V16a2 2 0 0 1-2-2V8.5A2.5 2.5 0 0 1 8.5 6Z"
                class="fill-white"
            />
            <path
                d="M9.5 10h5M9.5 12.5h3"
                fill="none"
                stroke-width="1.5"
                stroke-linecap="round"
                class="stroke-primary"
            />
        </svg>
    }
}
