use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A field whose border and halo take the brand colour on focus.
#[component]
pub fn Input05() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Email" }
            Input {
                r#type: "email",
                placeholder: "you@example.com",
                class: "focus-visible:border-primary/60 focus-visible:ring-primary/25 dark:focus-visible:border-primary/60 dark:focus-visible:ring-primary/30",
            }
        }
    }
}
