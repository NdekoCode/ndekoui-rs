use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field whose border and halo take the brand colour on focus.
#[component]
pub fn Textarea05() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Project brief" }
            Textarea {
                id: "{id}",
                placeholder: "Describe the goal in a few lines",
                class: "focus-visible:border-primary/60 focus-visible:ring-primary/20 dark:focus-visible:border-primary/60 dark:focus-visible:ring-primary/30",
            }
        }
    }
}
