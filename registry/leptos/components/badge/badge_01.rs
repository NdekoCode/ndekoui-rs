use leptos::prelude::*;

use crate::components::ui::badge::Badge;

/// The default badge on the soft brand pair.
#[component]
pub fn Badge01() -> impl IntoView {
    view! { <Badge>"Beta"</Badge> }
}
