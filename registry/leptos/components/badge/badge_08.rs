use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

/// An outline badge with a success dot.
#[component]
pub fn Badge08() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline class="gap-1.5">
            <span class="bg-success size-1.5 rounded-full" aria-hidden="true" />
            "Active"
        </Badge>
    }
}
