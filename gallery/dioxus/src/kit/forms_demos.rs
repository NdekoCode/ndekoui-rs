//! The demos of the forms group, as `app/kit/_demos/forms-demos.tsx` draws
//! them in ndekoui.

use dioxus::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;
use crate::components::ui::textarea::Textarea;

const PROJECT_DESCRIPTION: &str = concat!(
    "New pages for pricing, docs and the changelog.",
    "\n",
    "The hero shows a live demo instead of a screenshot.",
);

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

/// A project description of two lines, in a field that fits them.
#[component]
pub fn TextareaDemo() -> Element {
    rsx! {
        Textarea {
            class: "max-w-xs",
            "aria-label": "Project description",
            default_value: PROJECT_DESCRIPTION,
        }
    }
}
