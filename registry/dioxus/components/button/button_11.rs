use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::ui::button::Button;

/// A primary pill with a chevron that hints at more choices.
#[component]
pub fn Button11() -> Element {
    rsx! {
        Button {
            "Export"
            ChevronDownIcon { class: "-me-1 opacity-60" }
        }
    }
}
