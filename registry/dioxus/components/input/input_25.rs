use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

/// A search field that shows its keyboard shortcut on a key cap.
#[component]
pub fn Input25() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Search" }
            div { class: "relative",
                Input {
                    class: "pe-10",
                    r#type: "search",
                    placeholder: "Search docs",
                }
                span { class: "pointer-events-none absolute inset-y-0 end-0 flex items-center pe-1.5",
                    Kbd { "⌘K" }
                }
            }
        }
    }
}
