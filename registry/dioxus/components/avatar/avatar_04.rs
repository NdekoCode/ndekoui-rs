use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

/// An avatar with rounded corners.
#[component]
pub fn Avatar04() -> Element {
    rsx! {
        Avatar {
            class: "rounded-md",
            seed: "Kelly King",
            role: "img",
            aria_label: "Kelly King",
        }
    }
}
