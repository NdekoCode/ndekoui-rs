use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

/// A round add button that names itself in a tooltip.
#[component]
pub fn Button22() -> Element {
    let number_value = 0u32;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    rsx! {
        Tooltip {
            TooltipTrigger { delay: number_value, class, aria_label: "Add item", PlusIcon {
            } }
            TooltipContent { "Add item" }
        }
    }
}
