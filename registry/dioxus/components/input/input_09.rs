use dioxus::prelude::*;
use ndekoui_dioxus::icons::AtSignIcon;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// An at sign before a username.
#[component]
pub fn Input09() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Username" }
            div { class: "relative",
                Input { class: "peer ps-8", placeholder: "ada.lovelace" }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50",
                    AtSignIcon { class: "size-4" }
                }
            }
        }
    }
}
