use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button12() -> Element {
    rsx! {
        div { class: "inline-flex flex-wrap items-center gap-2",
            Button { variant: ButtonVariant::Ghost, "Cancel" }
            Button { "Save" }
        }
    }
}
