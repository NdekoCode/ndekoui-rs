use dioxus::prelude::*;

use crate::components::badge::Badge;

/// A badge with fully rounded ends.
#[component]
pub fn Badge02() -> Element {
    rsx! {
        Badge { class: "rounded-full", "Beta" }
    }
}
