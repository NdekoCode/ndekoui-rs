use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// An invalid field with the message that explains the fix.
#[component]
pub fn Textarea06() -> Element {
    let id = use_id();
    let error_id = format!("{id}-error");
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Feedback" }
            Textarea {
                id: "{id}",
                placeholder: "Leave a comment",
                default_value: "Hello!",
                aria_invalid: "true",
                aria_describedby: "{error_id}",
            }
            p { id: "{error_id}", class: "text-destructive-ink text-xs",
                "Write at least 10 characters so we can act on it."
            }
        }
    }
}
