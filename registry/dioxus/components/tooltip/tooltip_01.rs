use dioxus::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[component]
pub fn Tooltip01() -> Element {
    let number_value = 0u32;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    rsx! {
        Tooltip {
            TooltipTrigger { delay: number_value, class, "Publish" }
            TooltipContent { "Anyone with the link can view it" }
        }
    }
}
