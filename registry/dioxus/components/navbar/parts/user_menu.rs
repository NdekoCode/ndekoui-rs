use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BoltIcon, BookOpenIcon, Layers2Icon, LogOutIcon, PinIcon, UserPenIcon,
};
use ndekoui_dioxus::position::Align;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn UserMenu() -> Element {
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "rounded-full hover:bg-transparent",
    ]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class, aria_label: "Open account menu",
                Avatar { seed: "Keith Kennedy" }
            }
            DropdownMenuContent { align: Align::End, class: "max-w-64",
                DropdownMenuLabel { class: "flex min-w-0 flex-col gap-0.5",
                    span { class: "text-foreground truncate text-[13px]", "Keith Kennedy" }
                    span { class: "truncate font-normal", "keith.kennedy@example.com" }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuItem {
                        BoltIcon {
                        }
                        "Preferences"
                    }
                    DropdownMenuItem {
                        Layers2Icon {
                        }
                        "Workspaces"
                    }
                    DropdownMenuItem {
                        BookOpenIcon {
                        }
                        "Documentation"
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuItem {
                        PinIcon {
                        }
                        "Pinned items"
                    }
                    DropdownMenuItem {
                        UserPenIcon {
                        }
                        "Edit profile"
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuItem {
                    LogOutIcon {
                    }
                    "Log out"
                }
            }
        }
    }
}
