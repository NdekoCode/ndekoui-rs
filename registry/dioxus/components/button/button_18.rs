use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

/// An avatar with a chevron, ready to open an account menu.
#[component]
pub fn Button18() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            class: "h-auto p-0 hover:bg-transparent",
            aria_label: "Open account menu",
            Avatar { seed: "Keith Kennedy" }
            ChevronDownIcon { class: "opacity-60" }
        }
    }
}
