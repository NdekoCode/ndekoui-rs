use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

/// A ghost cancel next to the primary save.
#[component]
pub fn Button12() -> Element {
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Button { variant: ButtonVariant::Ghost, "Cancel" }
            Button { "Save" }
        }
    }
}
