use dioxus::prelude::*;
use ndekoui_dioxus::icons::MailIcon;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A mail icon at the end of an email field.
#[component]
pub fn Input10() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Email" }
            div { class: "relative",
                Input {
                    class: "peer pe-8",
                    r#type: "email",
                    placeholder: "you@example.com",
                }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex w-8 items-center justify-center peer-disabled:opacity-50",
                    MailIcon { class: "size-4" }
                }
            }
        }
    }
}
