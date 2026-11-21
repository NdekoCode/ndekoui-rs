use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checked box filled with the success hue instead of the primary.
#[component]
pub fn Checkbox03() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex items-center gap-2 [--primary:var(--success)] [--ring:var(--success)]",
            Checkbox { id: "{id}", default_checked: true }
            Label { r#for: "{id}", "Mark invoice as paid" }
        }
    }
}
