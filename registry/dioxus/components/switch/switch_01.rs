use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// A switch named for screen readers only.
#[component]
pub fn Switch01() -> Element {
    let id = use_id();
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Switch { id: "{id}" }
            Label { r#for: "{id}", class: "sr-only", "Enable notifications" }
        }
    }
}
