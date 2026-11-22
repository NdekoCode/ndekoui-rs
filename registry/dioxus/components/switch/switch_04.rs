use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// A dimmed switch that cannot be changed.
#[component]
pub fn Switch04() -> Element {
    let id = use_id();
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Switch { id: "{id}", disabled: true }
            Label { r#for: "{id}", class: "sr-only", "Single sign-on" }
        }
    }
}
