use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that starts at one line and grows up to five.
#[component]
pub fn Textarea19() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Message" }
            Textarea {
                id: "{id}",
                placeholder: "Write a message",
                class: "max-h-[6lh] min-h-8 py-1.5",
            }
        }
    }
}
