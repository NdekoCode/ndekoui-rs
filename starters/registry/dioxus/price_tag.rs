use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

#[component]
pub fn PriceTag(
    amount: String,
    /// The amount before a discount, struck through.
    before: Option<String>,
) -> Element {
    rsx! {
        span { class: "inline-flex items-center gap-1.5",
            Badge { variant: BadgeVariant::Success, {amount} }
            if let Some(before) = before {
                s { class: "text-muted-foreground text-xs", {before} }
            }
        }
    }
}
