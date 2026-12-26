use dioxus::prelude::*;

use crate::components::ui::spinner::Spinner;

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

pub fn render() -> Element {
    rsx! {
        SpinnerDemo {}
    }
}
