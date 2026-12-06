use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BoltIcon, BookOpenIcon, Layers2Icon, LogOutIcon, PinIcon, UserPenIcon,
};
use ndekoui_leptos::position::Align;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn UserMenu() -> impl IntoView {
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "rounded-full hover:bg-transparent",
    ]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class attr:aria-label="Open account menu">
                <Avatar seed="Keith Kennedy" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="max-w-64">
                <DropdownMenuLabel class="flex min-w-0 flex-col gap-0.5">
                    <span class="text-foreground truncate text-[13px]">"Keith Kennedy"</span>
                    <span class="truncate font-normal">"keith.kennedy@example.com"</span>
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
