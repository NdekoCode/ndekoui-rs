use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

/// A rounded-corner avatar with an online dot on its top corner.
#[component]
pub fn Avatar07() -> impl IntoView {
    view! {
        <div class="relative inline-flex">
            <Avatar
                class="rounded-md"
                seed="Kelly King"
                attr:role="img"
                attr:aria-label="Kelly King"
            />
            <span
                class="border-card bg-success absolute -end-1 -top-1 size-3 rounded-full border-2"
            >
                <span class="sr-only">"Online"</span>
            </span>
        </div>
    }
}
