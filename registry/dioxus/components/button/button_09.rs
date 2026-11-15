use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::ui::button::Button;

/// A primary pill whose arrow nudges forward on hover.
#[component]
pub fn Button09() -> Element {
    rsx! {
        Button {
            "Continue"
            ArrowRightIcon { class: "-me-1 opacity-60 transition-transform group-hover/button:translate-x-0.5" }
        }
    }
}
