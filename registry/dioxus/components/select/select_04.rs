use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A line of help under the field, linked to it for screen readers.
#[component]
pub fn Select04() -> Element {
    let id = use_id();
    let hint_id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Framework" }
            SelectNative { id: "{id}", aria_describedby: "{hint_id}",
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
            p { id: "{hint_id}", class: "text-muted-foreground text-xs",
                "We set up the starter project with this framework."
            }
        }
    }
}
