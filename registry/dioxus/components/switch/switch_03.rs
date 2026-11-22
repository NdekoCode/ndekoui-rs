use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// A switch that turns the success hue when it is on.
#[component]
pub fn Switch03() -> Element {
    let id = use_id();
    rsx! {
        div { class: "inline-flex items-center gap-2 [--primary:var(--success)] [--ring:var(--success)]",
            Switch { id: "{id}", default_checked: true }
            Label { r#for: "{id}", class: "sr-only", "Accept new orders" }
        }
    }
}
