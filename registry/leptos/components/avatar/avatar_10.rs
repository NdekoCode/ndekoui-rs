use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;

/// A rounded-corner avatar with an unread count.
#[component]
pub fn Avatar10() -> impl IntoView {
    view! {
        <div class="relative inline-flex">
            <Avatar
                class="rounded-md"
                seed="Kelly King"
                attr:role="img"
                attr:aria-label="Kelly King"
            />
            <Badge
                class="bg-primary text-primary-foreground ring-card absolute -top-2 left-full min-w-5 -translate-x-3 px-1 tabular-nums ring-2"
            >
                "6"
                <span class="sr-only">" unread messages"</span>
            </Badge>
        </div>
    }
}
