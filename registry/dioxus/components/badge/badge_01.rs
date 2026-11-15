use dioxus::prelude::*;

use crate::components::ui::badge::Badge;

/// The default badge on the soft brand pair.
#[component]
pub fn Badge01() -> Element {
    rsx! {
        Badge { "Beta" }
    }
}
