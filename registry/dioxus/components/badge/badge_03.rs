use dioxus::prelude::*;
use ndekoui_dioxus::icons::ZapIcon;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge03() -> Element {
    rsx! {
        Badge {
            ZapIcon { class: "-ms-0.5 opacity-60" }
            "Pro"
        }
    }
}
