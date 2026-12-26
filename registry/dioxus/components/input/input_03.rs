use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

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
