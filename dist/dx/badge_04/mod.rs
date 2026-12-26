use dioxus::prelude::*;

use crate::components::badge::Badge;

#[component]
pub fn Badge04() -> Element {
    rsx! {
        Badge { class: "min-w-5 px-1 tabular-nums", "6" }
    }
}
