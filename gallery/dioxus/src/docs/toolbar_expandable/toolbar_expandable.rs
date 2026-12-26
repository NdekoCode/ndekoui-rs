use dioxus::prelude::*;

use crate::components::core::toolbar_expandable::ToolbarExpandable as Toolbar;

#[component]
pub fn ToolbarExpandable() -> Element {
    rsx! {
        Toolbar {}
    }
}
