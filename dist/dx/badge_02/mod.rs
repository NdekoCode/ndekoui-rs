use dioxus::prelude::*;

use crate::components::badge::Badge;

#[component]
pub fn Badge02() -> Element {
    rsx! {
        Badge { class: "rounded-full", "Beta" }
    }
}
