use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const FILLED: &str = concat!(
    "bg-foreground/[0.04] shadow-none ring-transparent ",
    "dark:bg-foreground/[0.06] dark:ring-transparent ",
    "focus-visible:bg-card dark:focus-visible:bg-foreground/[0.04]",
);

/// A tinted field without an outline until it takes focus.
#[component]
pub fn Textarea07() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Note to self" }
            Textarea {
                id: "{id}",
                placeholder: "Jot something down",
                class: FILLED,
            }
        }
    }
}
