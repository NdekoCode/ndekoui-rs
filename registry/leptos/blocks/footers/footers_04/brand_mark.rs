use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn QuillmintMark(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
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
            <path d="M17.5 5.5c-6 .5-9.5 4.5-10 11l2-1.5c3-.5 6.5-3.5 8-9.5Z" class="fill-white" />
            <path
                d="M6.5 18.5h11"
                fill="none"
                stroke-width="1.5"
                stroke-linecap="round"
                class="stroke-white/60"
            />
        </svg>
    }
}
