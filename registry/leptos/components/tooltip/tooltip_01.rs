use leptos::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[component]
pub fn Tooltip01() -> impl IntoView {
    let number_value = 0u32;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    view! {
        <Tooltip>
            <TooltipTrigger delay=number_value class=class>"Publish"</TooltipTrigger>
            <TooltipContent>"Anyone with the link can view it"</TooltipContent>
        </Tooltip>
    }
}
