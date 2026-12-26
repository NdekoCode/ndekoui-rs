use dioxus::prelude::*;

use crate::components::badge::Badge;

#[component]
pub fn Badge01() -> Element {
    rsx! {
        Badge { "Beta" }
    }
}
