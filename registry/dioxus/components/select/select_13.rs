use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The label sits on the top edge of the field.
#[component]
pub fn Select13() -> Element {
    let id = use_id();
    rsx! {
        div { class: "group relative w-full max-w-xs",
            Label {
                r#for: "{id}",
                class: "bg-card absolute start-1.5 top-0 z-10 -translate-y-1/2 px-1 text-xs group-has-disabled:opacity-50",
                "Framework"
            }
            SelectNative { id: "{id}",
                option { value: "", disabled: true, selected: true, "Pick a framework" }
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
        }
    }
}
