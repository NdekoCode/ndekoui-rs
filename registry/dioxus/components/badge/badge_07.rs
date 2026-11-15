use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};

/// An outline badge with a success check.
#[component]
pub fn Badge07() -> Element {
    rsx! {
        Badge { variant: BadgeVariant::Outline,
            CheckIcon { stroke_width: 2.5, class: "text-success-foreground" }
            "Verified"
        }
    }
}
