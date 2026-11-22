use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

/// A round add button that names itself in a tooltip.
#[component]
pub fn Button22() -> impl IntoView {
    let number_value = 0u32;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    view! {
        <Tooltip>
            <TooltipTrigger delay=number_value class=class attr:aria-label="Add item">
                <PlusIcon />
            </TooltipTrigger>
            <TooltipContent>"Add item"</TooltipContent>
        </Tooltip>
    }
}
