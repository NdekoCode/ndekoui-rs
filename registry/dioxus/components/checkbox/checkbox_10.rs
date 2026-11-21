use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A full-width row with the label first and the box at the end.
#[component]
pub fn Checkbox10() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full items-center justify-between gap-2",
            Checkbox { id: "{id}", class: "order-1" }
            Label { r#for: "{id}", "Show completed tasks" }
        }
    }
}
