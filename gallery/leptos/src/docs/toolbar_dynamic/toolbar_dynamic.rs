//! The toolbar that widens into a search field.

use leptos::prelude::*;

use crate::components::core::toolbar_dynamic::ToolbarDynamic as Toolbar;

#[component]
pub fn ToolbarDynamic() -> impl IntoView {
    view! { <Toolbar /> }
}
