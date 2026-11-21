use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A field on a soft grey fill without an outline.
#[component]
pub fn Input07() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Email" }
            Input {
                r#type: "email",
                placeholder: "you@example.com",
                class: "bg-foreground/[0.04] dark:bg-foreground/[0.06] shadow-none ring-transparent dark:ring-transparent",
            }
        }
    }
}
