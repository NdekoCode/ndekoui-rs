use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// An email field with its label above.
#[component]
pub fn Input01() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Email" }
            Input { r#type: "email", placeholder: "you@example.com" }
        }
    }
}
