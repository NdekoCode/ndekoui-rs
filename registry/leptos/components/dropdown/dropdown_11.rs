use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BoltIcon, BookOpenIcon, CircleUserRoundIcon, Layers2Icon, LogOutIcon, PinIcon, UserPenIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

/// A header with avatar, name and email over icon actions.
#[component]
pub fn Dropdown11() -> impl IntoView {
    let class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Icon)]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class attr:aria-label="Open account menu">
                <CircleUserRoundIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="max-w-64">
                <DropdownMenuLabel class="flex items-center gap-2.5">
                    <Avatar attr:aria-hidden="true" seed="Keith Kennedy" />
                    <span class="flex min-w-0 flex-col gap-0.5">
                        <span class="text-foreground truncate text-[13px]">"Keith Kennedy"</span>
                        <span class="truncate font-normal">"keith.kennedy@example.com"</span>
                    </span>
                </DropdownMenuLabel>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <BoltIcon />
                        "Preferences"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Layers2Icon />
                        "Workspaces"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <BookOpenIcon />
                        "Documentation"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <PinIcon />
                        "Pinned items"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <UserPenIcon />
                        "Edit profile"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem>
                    <LogOutIcon />
                    "Log out"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
