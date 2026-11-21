use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that starts at two lines before it grows.
#[component]
pub fn Textarea08() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Reply" }
            Textarea {
                id: "{id}",
                placeholder: "Write a short reply",
                class: "min-h-12",
                rows: "2",
            }
        }
    }
}
