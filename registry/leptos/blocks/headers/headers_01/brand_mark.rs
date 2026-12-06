use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn LoomboardMark(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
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
            <rect x="6" y="6" width="3" height="12" rx="1.5" class="fill-white" />
            <rect x="10.5" y="6" width="3" height="8" rx="1.5" class="fill-white/80" />
            <rect x="15" y="6" width="3" height="10" rx="1.5" class="fill-white/60" />
        </svg>
    }
}
