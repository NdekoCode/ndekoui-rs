use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

/// An outline badge with a warning dot.
#[component]
pub fn Badge09() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline class="gap-1.5">
            <span class="bg-warning size-1.5 rounded-full" aria-hidden="true" />
            "Pending"
        </Badge>
    }
}
