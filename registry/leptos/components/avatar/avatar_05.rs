use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

/// An avatar with a success dot for someone online.
#[component]
pub fn Avatar05() -> impl IntoView {
    view! {
        <div class="relative inline-flex">
            <Avatar seed="Kelly King" attr:role="img" attr:aria-label="Kelly King" />
            <span
                class="border-card bg-success absolute -end-0.5 -bottom-0.5 size-3 rounded-full border-2"
            >
                <span class="sr-only">"Online"</span>
            </span>
        </div>
    }
}
