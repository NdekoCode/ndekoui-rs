use dioxus::prelude::*;

use crate::components::button::Button;

/// The default pill for the main action of a surface.
#[component]
pub fn Button01() -> Element {
    rsx! {
        Button { "Create project" }
    }
}
