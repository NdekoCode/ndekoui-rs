use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;

#[component]
pub fn Avatar09() -> impl IntoView {
    view! {
        <div class="relative inline-flex">
            <Avatar seed="Kelly King" attr:role="img" attr:aria-label="Kelly King" />
            <Badge
                class="bg-primary text-primary-foreground ring-card absolute start-full -top-1.5 -ms-3.5 min-w-5 px-1 tabular-nums ring-2"
            >
                "6"
                <span class="sr-only">" unread messages"</span>
            </Badge>
        </div>
    }
}
