use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// The protocol written inside the field before the address.
#[component]
pub fn Input11() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Website" }
            div { class: "relative",
                Input { class: "peer ps-15", placeholder: "acme.dev" }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 text-[13px] select-none peer-disabled:opacity-50",
                    "https://"
                }
            }
        }
    }
}
