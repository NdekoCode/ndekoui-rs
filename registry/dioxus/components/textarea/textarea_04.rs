use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that says it is optional beside its label.
#[component]
pub fn Textarea04() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            div { class: "flex items-center justify-between gap-1",
                Label { r#for: "{id}", "Delivery notes" }
                span { class: "text-muted-foreground text-xs", "Optional" }
            }
            Textarea {
                id: "{id}",
                placeholder: "Gate code, floor, where to leave it",
            }
        }
    }
}
