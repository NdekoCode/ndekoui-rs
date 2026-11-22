use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const SMALL_SWITCH: &str = concat!(
    "h-4 w-6 ",
    "[&_[data-slot=switch-thumb]]:size-3 ",
    "[&_[data-slot=switch-thumb][data-checked]]:translate-x-2 ",
    "active:[&_[data-slot=switch-thumb]]:w-4 ",
    "active:[&_[data-slot=switch-thumb][data-checked]]:translate-x-1",
);

/// A smaller track and thumb for dense rows.
#[component]
pub fn Switch02() -> Element {
    let id = use_id();
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Switch { id: "{id}", class: SMALL_SWITCH }
            Label { r#for: "{id}", class: "sr-only", "Compact mode" }
        }
    }
}
