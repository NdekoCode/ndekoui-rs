use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field with a short hint below, read out with the field.
#[component]
pub fn Textarea03() -> Element {
    let id = use_id();
    let hint_id = format!("{id}-hint");
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Bug report" }
            Textarea {
                id: "{id}",
                placeholder: "What did you expect, and what happened instead?",
                aria_describedby: "{hint_id}",
            }
            p { id: "{hint_id}", class: "text-muted-foreground text-xs",
                "Steps to reproduce help us fix it faster."
            }
        }
    }
}
