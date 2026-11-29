use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

/// Explains why the button cannot be pressed yet.
#[component]
pub fn Tooltip03() -> impl IntoView {
    let number_value = 0u32;
    let class = cn(&[
        &button_variants(ButtonVariant::Outline, ButtonSize::Sm),
        "data-disabled:pointer-events-auto data-disabled:cursor-not-allowed",
    ]);
    view! {
        <Tooltip>
            <TooltipTrigger
                delay=number_value
                close_on_click=false
                class=class
                button_disabled=true
                focusable_when_disabled=true
            >
                "Merge"
            </TooltipTrigger>
            <TooltipContent>"Needs one more approval to merge"</TooltipContent>
        </Tooltip>
    }
}
