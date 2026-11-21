use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A dimmed field and label that cannot be edited.
#[component]
pub fn Textarea09() -> Element {
    let id = use_id();
    rsx! {
        div { class: "group flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", class: "group-has-disabled:opacity-50", "Comment" }
            Textarea {
                id: "{id}",
                disabled: true,
                placeholder: "Comments are closed",
            }
        }
    }
}
