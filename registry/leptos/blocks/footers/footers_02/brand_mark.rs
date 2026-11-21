use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn TallyfoldMark(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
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
                d="M7.5 5.5h6l3 3v9a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1v-11a1 1 0 0 1 1-1Z"
                class="fill-white"
            />
            <path d="M13.5 5.5v3h3Z" class="fill-white/60" />
            <path
                d="M9 12h6M9 15h4"
                fill="none"
                stroke-width="1.5"
                stroke-linecap="round"
                class="stroke-primary"
            />
        </svg>
    }
}
