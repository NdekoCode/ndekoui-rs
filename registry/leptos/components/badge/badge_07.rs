use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};

/// An outline badge with a success check.
#[component]
pub fn Badge07() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <CheckIcon stroke_width=2.5 class="text-success-foreground" />
            "Verified"
        </Badge>
    }
}
