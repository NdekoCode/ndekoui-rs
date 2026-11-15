use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

/// An avatar with a grey dot for someone offline.
#[component]
pub fn Avatar06() -> impl IntoView {
    view! {
        <div class="relative inline-flex">
            <Avatar seed="Kelly King" attr:role="img" attr:aria-label="Kelly King" />
            <span
                class="border-card bg-muted-foreground absolute -end-0.5 -bottom-0.5 size-3 rounded-full border-2"
            >
                <span class="sr-only">"Offline"</span>
            </span>
        </div>
    }
}
