use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The field is as wide as its longest option.
#[component]
pub fn Select10() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Framework" }
            div { class: "w-fit",
                SelectNative { id: "{id}",
                    option { value: "react", "React" }
                    option { value: "nextjs", "Next.js" }
                    option { value: "astro", "Astro" }
                    option { value: "gatsby", "Gatsby" }
                }
            }
        }
    }
}
