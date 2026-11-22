use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A browser select on the field recipe, with a label.
#[component]
pub fn Select01() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Framework" }
            SelectNative { id: "{id}",
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
        }
    }
}
