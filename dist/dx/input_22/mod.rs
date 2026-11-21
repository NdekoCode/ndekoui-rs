use dioxus::prelude::*;

use crate::components::button::{Button, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

/// An email field next to an outline Subscribe pill.
#[component]
pub fn Input22() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Newsletter" }
            div { class: "flex gap-2",
                Input {
                    class: "flex-1",
                    r#type: "email",
                    placeholder: "you@example.com",
                }
                Button { variant: ButtonVariant::Outline, r#type: "submit", "Subscribe" }
            }
        }
    }
}
