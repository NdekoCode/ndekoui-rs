use leptos::prelude::*;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge02() -> impl IntoView {
    view! { <Badge class="rounded-full">"Beta"</Badge> }
}
