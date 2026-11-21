//! The field's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;

/// A field with a description, and one marked invalid with its error.
#[component]
pub fn FieldDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-5",
            Field {
                FieldLabel { "Email" }
                Input { r#type: "email", placeholder: "you@example.com" }
                FieldDescription { "We send the sign-in code to this address." }
            }
            Field { invalid: true,
                FieldLabel { "Workspace URL" }
                Input { default_value: "my workspace" }
                FieldError { matching: ErrorMatch::Always, "Use letters, numbers and dashes only." }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        FieldDemo {}
    }
}
