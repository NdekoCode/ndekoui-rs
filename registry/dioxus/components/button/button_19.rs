use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button19() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            class: "aspect-square max-sm:p-0",
            PlusIcon { class: "opacity-60 sm:-ms-1" }
            span { class: "max-sm:sr-only", "Add item" }
        }
    }
}
