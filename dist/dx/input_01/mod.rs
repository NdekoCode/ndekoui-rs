use dioxus::prelude::*;

use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

#[component]
pub fn Input01() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Email" }
            Input { r#type: "email", placeholder: "you@example.com" }
        }
    }
}
