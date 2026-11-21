use dioxus::prelude::*;

use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

/// A field whose label carries a required mark.
#[component]
pub fn Input02() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel {
                "Email"
                span { class: "text-destructive-ink -ms-1", aria_hidden: "true", "*" }
            }
            Input {
                r#type: "email",
                placeholder: "you@example.com",
                required: true,
            }
        }
    }
}
