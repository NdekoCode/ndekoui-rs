use dioxus::prelude::*;

use crate::components::ui::button::Button;

#[component]
pub fn Button01() -> Element {
    rsx! {
        Button { "Create project" }
    }
}
