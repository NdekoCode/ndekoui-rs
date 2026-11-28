use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Side,
};

/// A compact explanation with one action, too rich for a tooltip.
#[component]
pub fn Popover04() -> impl IntoView {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <Popover>
            <PopoverTrigger class=class>"About previews"</PopoverTrigger>
            <PopoverContent side=Side::Top class="flex w-64 flex-col gap-3 p-3">
                <div class="flex flex-col gap-1">
                    <PopoverTitle class="text-[13px]">"Branch previews"</PopoverTitle>
                    <PopoverDescription class="text-xs">
                        "Every pull request gets its own preview link. Turn them on in the project settings."
                    </PopoverDescription>
                </div>
                <Button size=ButtonSize::Sm class="self-start">"Open settings"</Button>
            </PopoverContent>
        </Popover>
    }
}
