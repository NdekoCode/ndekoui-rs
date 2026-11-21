use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checkbox and its label dimmed because they cannot be changed.
#[component]
pub fn Checkbox04() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox { id: "{id}", disabled: true }
            Label {
                r#for: "{id}",
                class: "peer-data-disabled:cursor-not-allowed peer-data-disabled:opacity-50",
                "Sync with calendar"
            }
        }
    }
}
