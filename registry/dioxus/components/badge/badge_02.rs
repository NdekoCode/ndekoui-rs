use dioxus::prelude::*;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge02() -> Element {
    rsx! {
        Badge { class: "rounded-full", "Beta" }
    }
}
