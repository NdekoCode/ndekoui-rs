use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CircleUserRoundIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

/// Shows who is signed in above the account actions.
#[component]
pub fn Dropdown10() -> impl IntoView {
    let class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Icon)]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class attr:aria-label="Open account menu">
                <CircleUserRoundIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="max-w-64">
                <DropdownMenuLabel class="flex flex-col gap-0.5">
                    "Signed in as"
                    <span class="text-foreground truncate font-normal">
                        "keith.kennedy@example.com"
                    </span>
                </DropdownMenuLabel>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>"Profile"</DropdownMenuItem>
                    <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    <DropdownMenuItem>"Billing"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem>"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
