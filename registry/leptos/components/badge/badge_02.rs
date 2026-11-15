use leptos::prelude::*;

use crate::components::ui::badge::Badge;

/// A badge with fully rounded ends.
#[component]
pub fn Badge02() -> impl IntoView {
    view! { <Badge class="rounded-full">"Beta"</Badge> }
}
