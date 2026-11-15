use dioxus::prelude::*;

use crate::components::ui::badge::Badge;

/// A badge with fully rounded ends.
#[component]
pub fn Badge02() -> Element {
    rsx! {
        Badge { class: "rounded-full", "Beta" }
    }
}
