use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArchiveIcon;

use crate::components::ui::button::Button;

/// A primary pill with a dimmed icon before its label.
#[component]
pub fn Button04() -> Element {
    rsx! {
        Button {
            ArchiveIcon { class: "-ms-1 opacity-60" }
            "Archive"
        }
    }
}
