use dioxus::prelude::*;

use crate::components::avatar::Avatar;
use crate::components::badge::Badge;

/// A rounded-corner avatar with an unread count.
#[component]
pub fn Avatar10() -> Element {
    rsx! {
        div { class: "relative inline-flex",
            Avatar {
                class: "rounded-md",
                seed: "Kelly King",
                role: "img",
                aria_label: "Kelly King",
            }
            Badge { class: "bg-primary text-primary-foreground ring-card absolute -top-2 left-full min-w-5 -translate-x-3 px-1 tabular-nums ring-2",
                "6"
                span { class: "sr-only", " unread messages" }
            }
        }
    }
}
