//! `app/docs/text-3d-flip/text-3d-flip-nav.tsx` of ndekoui.

use crate::components::core::text_3d_flip::Text3DFlip;
use crate::components::ui::button::{Button, ButtonVariant};
use leptos::prelude::*;

const LINKS: [&str; 4] = ["Overview", "Templates", "Change log", "Pricing"];

#[component]
pub fn Text3DFlipNav() -> impl IntoView {
    let mut links = Vec::new();
    for label in LINKS {
        links.push(view! {
            <Button variant=ButtonVariant::Ghost href="#" class="text-muted-foreground">
                <Text3DFlip text=label back_class="text-primary-ink" />
            </Button>
        });
    }

    view! {
        <nav aria-label="Product" class="flex flex-wrap items-center gap-1">
            {links}
        </nav>
    }
}
