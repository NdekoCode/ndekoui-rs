use dioxus::prelude::*;

use crate::components::ui::badge::Badge;

/// A compact badge that holds a single count.
#[component]
pub fn Badge04() -> Element {
    rsx! {
        Badge { class: "min-w-5 px-1 tabular-nums", "6" }
    }
}
