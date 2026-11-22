use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const SQUARE_SWITCH: &str = "rounded-sm [&_[data-slot=switch-thumb]]:rounded-[4px]";

/// A switch with a rounded square track and thumb.
#[component]
pub fn Switch05() -> Element {
    let id = use_id();
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Switch { id: "{id}", class: SQUARE_SWITCH }
            Label { r#for: "{id}", class: "sr-only", "Snap to grid" }
        }
    }
}
