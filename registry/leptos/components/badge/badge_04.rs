use leptos::prelude::*;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge04() -> impl IntoView {
    view! { <Badge class="min-w-5 px-1 tabular-nums">"6"</Badge> }
}
