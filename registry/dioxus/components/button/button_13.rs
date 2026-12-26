use dioxus::prelude::*;
use ndekoui_dioxus::icons::LoaderIcon;

use crate::components::ui::button::Button;

#[component]
pub fn Button13() -> Element {
    rsx! {
        Button { disabled: true,
            LoaderIcon { class: "-ms-1 animate-spin" }
            "Saving"
        }
    }
}
