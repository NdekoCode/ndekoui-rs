use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::badge::{BadgeVariant, badge_variants};

/// A badge that is a link and deepens its tint on hover.
#[component]
pub fn Badge05() -> impl IntoView {
    let class = cn(&[
        &badge_variants(BadgeVariant::Default),
        &cn(&["hover:bg-primary/15 transition-colors", FOCUS_RING]),
    ]);
    view! { <a href="#" data-slot="badge" class=class>"Changelog"</a> }
}
