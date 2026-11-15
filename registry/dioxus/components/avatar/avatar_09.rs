use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;

/// An avatar with an unread count.
#[component]
pub fn Avatar09() -> Element {
    rsx! {
        div { class: "relative inline-flex",
            Avatar { seed: "Kelly King", role: "img", aria_label: "Kelly King" }
            Badge { class: "bg-primary text-primary-foreground ring-card absolute -top-1.5 left-full min-w-5 -translate-x-3.5 px-1 tabular-nums ring-2",
                "6"
                span { class: "sr-only", " unread messages" }
            }
        }
    }
}
