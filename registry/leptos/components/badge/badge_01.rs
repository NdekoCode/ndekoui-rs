use leptos::prelude::*;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge01() -> impl IntoView {
    view! { <Badge>"Beta"</Badge> }
}
