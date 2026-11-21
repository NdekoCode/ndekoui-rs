use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A required field marked with an asterisk after its label.
#[component]
pub fn Textarea02() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", class: "gap-1",
                "Message"
                span { class: "text-destructive-ink", aria_hidden: "true", "*" }
            }
            Textarea {
                id: "{id}",
                placeholder: "Tell us what happened",
                required: true,
            }
        }
    }
}
