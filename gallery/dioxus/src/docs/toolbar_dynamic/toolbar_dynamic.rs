use dioxus::prelude::*;

use crate::components::core::toolbar_dynamic::ToolbarDynamic as Toolbar;

#[component]
pub fn ToolbarDynamic() -> Element {
    rsx! {
        Toolbar {}
    }
}
