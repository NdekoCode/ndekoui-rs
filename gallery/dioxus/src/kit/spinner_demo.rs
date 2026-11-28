//! The spinner demo, as `app/kit/_demos/feedback-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::spinner::Spinner;

/// A spinner alone, then one beside the words it stands for.
#[component]
pub fn SpinnerDemo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-4",
            Spinner {}
            p { class: "text-muted-foreground flex items-center gap-2 text-[13px]",
                Spinner { label: "Loading comments" }
                span { "aria-hidden": "true", "Loading comments" }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        SpinnerDemo {}
    }
}
