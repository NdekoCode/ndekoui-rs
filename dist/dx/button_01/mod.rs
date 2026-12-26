use dioxus::prelude::*;

use crate::components::button::Button;

#[component]
pub fn Button01() -> Element {
    rsx! {
        Button { "Create project" }
    }
}
