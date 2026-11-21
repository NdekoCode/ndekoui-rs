use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const STRUCK_LABEL: &str = concat!(
    "line-through decoration-transparent peer-data-checked:decoration-current ",
    "transition-[text-decoration-color] duration-150 ease-(--ease-out-strong)",
);

/// A task whose label is struck through once it is done.
#[component]
pub fn Checkbox05() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox { id: "{id}", default_checked: true }
            Label { r#for: "{id}", class: STRUCK_LABEL, "Draft the release notes" }
        }
    }
}
