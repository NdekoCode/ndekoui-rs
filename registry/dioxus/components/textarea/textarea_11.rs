use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field with its send button aligned to the end.
#[component]
pub fn Textarea11() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Comment" }
            Textarea { id: "{id}", placeholder: "Leave a comment" }
            div { class: "flex justify-end",
                Button { variant: ButtonVariant::Outline, "Send comment" }
            }
        }
    }
}
