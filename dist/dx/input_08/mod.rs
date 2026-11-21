use dioxus::prelude::*;

use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

/// A field and its label dimmed while it cannot be edited.
#[component]
pub fn Input08() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs", disabled: true,
            FieldLabel { "Email" }
            Input { r#type: "email", placeholder: "you@example.com" }
        }
    }
}
