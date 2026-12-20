//! The toolbar whose tools open a panel above it.

use dioxus::prelude::*;

use crate::components::core::toolbar_expandable::ToolbarExpandable as Toolbar;

#[component]
pub fn ToolbarExpandable() -> Element {
    rsx! {
        Toolbar {}
    }
}
