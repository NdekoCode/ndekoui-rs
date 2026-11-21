use dioxus::prelude::*;

use crate::components::recipes::ControlSize;
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

/// A small label sitting on the top edge of the field.
#[component]
pub fn Input31() -> Element {
    rsx! {
        Field { class: "relative w-full max-w-xs",
            FieldLabel { class: "bg-card absolute start-2 top-0 z-10 -translate-y-1/2 px-1 text-xs",
                "Email"
            }
            Input {
                size: ControlSize::Lg,
                r#type: "email",
                placeholder: "you@example.com",
            }
        }
    }
}
