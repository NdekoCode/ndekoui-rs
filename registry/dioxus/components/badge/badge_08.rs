use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

/// An outline badge with a success dot.
#[component]
pub fn Badge08() -> Element {
    rsx! {
        Badge { variant: BadgeVariant::Outline, class: "gap-1.5",
            span {
                class: "bg-success size-1.5 rounded-full",
                aria_hidden: "true",
            }
            "Active"
        }
    }
}
