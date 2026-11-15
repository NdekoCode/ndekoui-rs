//! The demos of the forms group, as `app/kit/_demos/forms-demos.tsx` draws
//! them in ndekoui.

use dioxus::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;

/// An email field, a small search field, a large field with a value, and a
/// disabled one.
#[component]
pub fn InputDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Input {
                r#type: "email",
                placeholder: "you@example.com",
                "aria-label": "Email",
            }
            Input {
                r#type: "search",
                size: ControlSize::Sm,
                placeholder: "Search tasks",
                "aria-label": "Search tasks",
            }
            Input {
                size: ControlSize::Lg,
                default_value: "Atlas Studio",
                "aria-label": "Workspace name",
            }
            Input {
                disabled: true,
                default_value: "atlas.example.com",
                "aria-label": "Workspace address",
            }
        }
    }
}
