//! `app/docs/text-3d-flip/text-3d-flip-nav.tsx` of ndekoui.

use crate::components::core::text_3d_flip::Text3DFlip;
use crate::components::ui::button::{Button, ButtonVariant};
use dioxus::prelude::*;

const LINKS: [&str; 4] = ["Overview", "Templates", "Change log", "Pricing"];

#[component]
pub fn Text3DFlipNav() -> Element {
    rsx! {
        nav {
            "aria-label": "Product",
            class: "flex flex-wrap items-center gap-1",
            for label in LINKS {
                Button {
                    key: "{label}",
                    variant: ButtonVariant::Ghost,
                    href: "#",
                    class: "text-muted-foreground",
                    Text3DFlip { text: label, back_class: "text-primary-ink" }
                }
            }
        }
    }
}
