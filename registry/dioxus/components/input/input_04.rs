use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A label with an Optional hint on its right.
#[component]
pub fn Input04() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            div { class: "flex items-center justify-between gap-2",
                FieldLabel { "Backup email" }
                span { class: "text-muted-foreground text-xs", "Optional" }
            }
            Input { r#type: "email", placeholder: "you@example.com" }
        }
    }
}
