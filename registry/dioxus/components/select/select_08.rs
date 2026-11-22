use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A field and its label dimmed while the choice is locked.
#[component]
pub fn Select08() -> Element {
    let id = use_id();
    rsx! {
        div { class: "group flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", class: "group-has-disabled:opacity-50", "Framework" }
            SelectNative { id: "{id}", disabled: true,
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
        }
    }
}
