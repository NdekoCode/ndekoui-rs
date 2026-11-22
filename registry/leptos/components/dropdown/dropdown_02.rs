use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// The menu takes at least the width of the button that opens it.
#[component]
pub fn Dropdown02() -> impl IntoView {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Export 1,284 contacts"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="min-w-(--anchor-width)">
                <DropdownMenuItem>"CSV file"</DropdownMenuItem>
                <DropdownMenuItem>"Excel workbook"</DropdownMenuItem>
                <DropdownMenuItem>"vCard file"</DropdownMenuItem>
                <DropdownMenuItem>"Plain text"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
