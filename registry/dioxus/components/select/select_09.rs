use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// An asterisk after the label marks a field the form needs.
#[component]
pub fn Select09() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", class: "gap-1",
                "Framework"
                span { class: "text-destructive-ink", aria_hidden: "true", "*" }
            }
            SelectNative { id: "{id}", required: true,
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
        }
    }
}
