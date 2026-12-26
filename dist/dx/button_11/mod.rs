use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::button::Button;

#[component]
pub fn Button11() -> Element {
    rsx! {
        Button {
            "Export"
            ChevronDownIcon { class: "-me-1 opacity-60" }
        }
    }
}
