use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowLeftIcon;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button08() -> Element {
    rsx! {
        Button { variant: ButtonVariant::Ghost,
            ArrowLeftIcon { class: "-ms-1 opacity-60 transition-transform group-hover/button:-translate-x-0.5" }
            "Back"
        }
    }
}
