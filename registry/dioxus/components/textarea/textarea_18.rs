use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const READ_ONLY: &str = concat!(
    "read-only:bg-foreground/[0.03] read-only:shadow-none ",
    "dark:read-only:bg-foreground/[0.02]",
);

/// A flat, tinted field whose text can be read and copied.
#[component]
pub fn Textarea18() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Release notes" }
            Textarea {
                id: "{id}",
                class: READ_ONLY,
                default_value: "Version 2.4 adds offline drafts and fixes the sync delay on large projects.",
                readonly: true,
            }
        }
    }
}
