use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A browser list where several options can be picked.
#[component]
pub fn Select48() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Frameworks" }
            SelectNative { id: "{id}", multiple: true,
                option { value: "react", selected: true, "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", selected: true, "Astro" }
                option { value: "gatsby", "Gatsby" }
                option { value: "vue", "Vue" }
                option { value: "angular", "Angular" }
            }
        }
    }
}
