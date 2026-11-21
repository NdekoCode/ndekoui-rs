use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A labelled field that grows with its text.
#[component]
pub fn Textarea01() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Comment" }
            Textarea { id: "{id}", placeholder: "Leave a comment" }
        }
    }
}
