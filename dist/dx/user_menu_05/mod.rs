use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BellIcon, CircleUserRoundIcon, KeyboardIcon, LogOutIcon};
use ndekoui_dioxus::position::Align;

use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::user_menu_05::parts::face::notice;

const BAR: &str = "bg-card hairline-ring ring-border flex h-12 w-full min-w-0 max-w-sm items-center gap-1.5 rounded-xl pr-2.5 pl-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const AVATAR_BUTTON: &str = "focus-visible:ring-ring/25 data-popup-open:ring-foreground/10 ml-1 flex rounded-full outline-none transition-[box-shadow,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-[0.97] data-popup-open:ring-[3px] motion-reduce:active:scale-100";

const HEAD: &str = "flex items-center gap-2.5 px-2 py-2";

#[component]
pub fn UserMenu05() -> Element {
    rsx! {
        div { class: BAR,
            p { class: "min-w-0 flex-1 truncate text-sm font-medium", "Orders" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "text-muted-foreground",
                aria_label: "Notifications",
                onclick: notice("Your notifications would open here"),
                BellIcon {}
            }
            DropdownMenu {
                DropdownMenuTrigger { class: AVATAR_BUTTON, aria_label: "Account of Rosa Lind",
                    Avatar { seed: "Rosa Lind", class: "size-7" }
                }
                DropdownMenuContent { align: Align::End, class: "w-60",
                    div { class: HEAD,
                        Avatar { seed: "Rosa Lind", class: "size-9" }
                        div { class: "min-w-0",
                            p { class: "truncate text-[13px] font-medium", "Rosa Lind" }
                            p { class: "text-muted-foreground truncate text-xs", "rosa@halden.example" }
                        }
                    }
                    DropdownMenuItem { onclick: notice("Your account would open here"),
                        CircleUserRoundIcon {}
                        "Manage account"
                    }
                    DropdownMenuItem { onclick: notice("The keyboard guide would open here"),
                        KeyboardIcon {}
                        "Keyboard shortcuts"
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { onclick: notice("You would be signed out here"),
                        LogOutIcon {}
                        "Sign out"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
