use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// A round outline button with a plus icon.
#[component]
pub fn Button20() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            aria_label: "Add item",
            PlusIcon {
            }
        }
    }
}
