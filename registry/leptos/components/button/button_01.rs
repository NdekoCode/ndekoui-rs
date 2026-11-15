use leptos::prelude::*;

use crate::components::ui::button::Button;

/// The default pill for the main action of a surface.
#[component]
pub fn Button01() -> impl IntoView {
    view! { <Button>"Create project"</Button> }
}
