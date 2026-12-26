use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArchiveIcon;

use crate::components::ui::button::Button;

#[component]
pub fn Button04() -> Element {
    rsx! {
        Button {
            ArchiveIcon { class: "-ms-1 opacity-60" }
            "Archive"
        }
    }
}
