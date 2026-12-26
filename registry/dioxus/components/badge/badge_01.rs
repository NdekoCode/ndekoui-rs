use dioxus::prelude::*;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge01() -> Element {
    rsx! {
        Badge { "Beta" }
    }
}
