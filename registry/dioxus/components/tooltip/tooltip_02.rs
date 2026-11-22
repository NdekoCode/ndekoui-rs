use dioxus::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

/// A tooltip that stays dark in both themes.
#[component]
pub fn Tooltip02() -> Element {
    let number_value = 0u32;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    rsx! {
        Tooltip {
            TooltipTrigger { delay: number_value, class, "Sync" }
            TooltipContent { class: "dark", "Last synced 4 minutes ago" }
        }
    }
}
