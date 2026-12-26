use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

#[component]
pub fn Input08() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs", disabled: true,
            FieldLabel { "Email" }
            Input { r#type: "email", placeholder: "you@example.com" }
        }
    }
}
