use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

#[component]
pub fn PriceTag(
    #[prop(into)] amount: String,
    /// The amount before a discount, struck through.
    #[prop(into, optional)]
    before: Option<String>,
) -> impl IntoView {
    view! {
        <span class="inline-flex items-center gap-1.5">
            <Badge variant=BadgeVariant::Success>{amount}</Badge>
            {before.map(|before| view! { <s class="text-muted-foreground text-xs">{before}</s> })}
        </span>
    }
}
