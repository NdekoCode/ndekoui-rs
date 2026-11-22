use leptos::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

/// A tooltip that stays dark in both themes.
#[component]
pub fn Tooltip02() -> impl IntoView {
    let number_value = 0u32;
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    view! {
        <Tooltip>
            <TooltipTrigger delay=number_value class=class>"Sync"</TooltipTrigger>
            <TooltipContent class="dark">"Last synced 4 minutes ago"</TooltipContent>
        </Tooltip>
    }
}
