use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// An invalid field with the message that says how to fix it.
#[component]
pub fn Select06() -> Element {
    let id = use_id();
    let error_id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Framework" }
            SelectNative {
                id: "{id}",
                aria_invalid: "true",
                aria_describedby: "{error_id}",
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", selected: true, "Gatsby" }
            }
            p { id: "{error_id}", class: "text-destructive-ink text-xs",
                "Gatsby is not available on the free plan. Pick another framework."
            }
        }
    }
}
