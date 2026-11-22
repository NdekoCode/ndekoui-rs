use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::EllipsisIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// A ghost icon button that opens four plain actions.
#[component]
pub fn Dropdown01() -> impl IntoView {
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class attr:aria-label="More actions">
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem>"Rename"</DropdownMenuItem>
                <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                <DropdownMenuItem>"Copy link"</DropdownMenuItem>
                <DropdownMenuItem>"Archive"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
