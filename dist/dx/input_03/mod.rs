use dioxus::prelude::*;

use crate::components::field::{Field, FieldDescription, FieldLabel};
use crate::components::input::Input;

/// A field with a short hint under it.
#[component]
pub fn Input03() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Email" }
            Input { r#type: "email", placeholder: "you@example.com" }
            FieldDescription { "We will not share your email with anyone." }
        }
    }
}
