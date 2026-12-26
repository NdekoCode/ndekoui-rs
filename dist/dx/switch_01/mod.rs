use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::label::Label;
use crate::components::switch::Switch;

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
