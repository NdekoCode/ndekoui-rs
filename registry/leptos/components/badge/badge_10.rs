use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

#[component]
pub fn Badge10() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline class="gap-1.5">
            <span class="bg-destructive size-1.5 rounded-full" aria-hidden="true" />
            "Failed"
        </Badge>
    }
}
