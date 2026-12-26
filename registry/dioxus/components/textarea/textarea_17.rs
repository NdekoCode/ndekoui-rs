use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

#[component]
pub fn Textarea17() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Meeting notes" }
            Textarea {
                id: "{id}",
                placeholder: "Decisions, owners and next steps",
                class: "field-sizing-fixed h-24",
            }
        }
    }
}
