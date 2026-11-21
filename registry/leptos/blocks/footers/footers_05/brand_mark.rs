use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn TidepostMark(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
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
                d="M5.5 10.5c2.2-1.8 4.3-1.8 6.5 0s4.3 1.8 6.5 0"
                fill="none"
                stroke-width="2"
                stroke-linecap="round"
                class="stroke-white"
            />
            <path
                d="M5.5 14.5c2.2-1.8 4.3-1.8 6.5 0s4.3 1.8 6.5 0"
                fill="none"
                stroke-width="2"
                stroke-linecap="round"
                class="stroke-white/60"
            />
        </svg>
    }
}
