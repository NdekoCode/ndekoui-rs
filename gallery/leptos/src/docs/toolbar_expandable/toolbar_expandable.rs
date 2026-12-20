//! The toolbar whose tools open a panel above it.

use leptos::prelude::*;

use crate::components::core::toolbar_expandable::ToolbarExpandable as Toolbar;

#[component]
pub fn ToolbarExpandable() -> impl IntoView {
    view! { <Toolbar /> }
}
