use leptos::prelude::*;
use ndekoui_leptos::icons::{BellIcon, CircleUserRoundIcon, KeyboardIcon, LogOutIcon};
use ndekoui_leptos::position::Align;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::notice;

const BAR: &str = "bg-card hairline-ring ring-border flex h-12 w-full min-w-0 max-w-sm items-center gap-1.5 rounded-xl pr-2.5 pl-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const AVATAR_BUTTON: &str = "focus-visible:ring-ring/25 data-popup-open:ring-foreground/10 ml-1 flex rounded-full outline-none transition-[box-shadow,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-[0.97] data-popup-open:ring-[3px] motion-reduce:active:scale-100";

const HEAD: &str = "flex items-center gap-2.5 px-2 py-2";

#[component]
pub fn UserMenu05() -> impl IntoView {
    view! {
        <div class=BAR>
            <p class="min-w-0 flex-1 truncate text-sm font-medium">"Orders"</p>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="text-muted-foreground"
                attr:aria-label="Notifications"
                on_click=notice("Your notifications would open here")
            >
                <BellIcon />
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger class=AVATAR_BUTTON attr:aria-label="Account of Rosa Lind">
                    <Avatar seed="Rosa Lind" class="size-7" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-60">
                    <div class=HEAD>
                        <Avatar seed="Rosa Lind" class="size-9" />
                        <div class="min-w-0">
                            <p class="truncate text-[13px] font-medium">"Rosa Lind"</p>
                            <p class="text-muted-foreground truncate text-xs">
                                "rosa@halden.example"
                            </p>
                        </div>
                    </div>
                    <DropdownMenuItem on_click=notice("Your account would open here")>
                        <CircleUserRoundIcon />
                        "Manage account"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=notice("The keyboard guide would open here")>
                        <KeyboardIcon />
                        "Keyboard shortcuts"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=notice("You would be signed out here")>
                        <LogOutIcon />
                        "Sign out"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
