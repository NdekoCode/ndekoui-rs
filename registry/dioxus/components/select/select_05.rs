use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The hairline and the focus halo take the brand colour.
#[component]
pub fn Select05() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Framework" }
            SelectNative {
                id: "{id}",
                class: "ring-primary/40 focus-visible:border-primary/60 focus-visible:ring-primary/25 dark:ring-primary/45 dark:focus-visible:border-primary/60",
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
        }
    }
}
