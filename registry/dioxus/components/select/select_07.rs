use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A grey fill without a hairline, for dense forms.
#[component]
pub fn Select07() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Framework" }
            SelectNative {
                id: "{id}",
                class: "bg-foreground/[0.05] dark:bg-foreground/[0.07] shadow-none ring-transparent dark:ring-transparent",
                option { value: "react", "React" }
                option { value: "nextjs", "Next.js" }
                option { value: "astro", "Astro" }
                option { value: "gatsby", "Gatsby" }
            }
        }
    }
}
