use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

/// An outline badge with a destructive dot.
#[component]
pub fn Badge10() -> Element {
    rsx! {
        Badge { variant: BadgeVariant::Outline, class: "gap-1.5",
            span {
                class: "bg-destructive size-1.5 rounded-full",
                aria_hidden: "true",
            }
            "Failed"
        }
    }
}
