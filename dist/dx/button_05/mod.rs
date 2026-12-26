use dioxus::prelude::*;
use ndekoui_dioxus::icons::TrashIcon;

use crate::components::button::{Button, ButtonVariant};

#[component]
pub fn Button05() -> Element {
    rsx! {
        Button { variant: ButtonVariant::Destructive,
            TrashIcon { class: "-ms-1 opacity-60" }
            "Delete"
        }
    }
}
