use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, CommandIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon,
};
use ndekoui_dioxus::position::{Align, Side};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Person;
use super::sidebar_parts::PersonAvatar;

const TRIGGER: &str = "flex h-9 w-full min-w-0 items-center gap-2 rounded-md px-1 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// Who is signed in, then the account's pages and the way out.
#[component]
fn AccountMenuItems(person: &'static Person) -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5 px-2 py-2",
            PersonAvatar { person }
            div { class: "min-w-0",
                p { class: "truncate text-[13px] font-medium", "{person.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{person.role}" }
            }
        }
        DropdownMenuSeparator {}
        DropdownMenuItem {
            UserIcon {}
            "Profile"
        }
        DropdownMenuItem {
            SettingsIcon {}
            "Preferences"
        }
        DropdownMenuItem {
            CommandIcon {}
            "Keyboard shortcuts"
            Kbd { class: "ml-auto", "?" }
        }
        DropdownMenuItem {
            LifeBuoyIcon {}
            "Help and docs"
        }
        DropdownMenuSeparator {}
        DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
            LogOutIcon {}
            "Log out"
        }
    }
}

/// The signed-in person at the foot of the sidebar, opening their account menu. On the rail
/// only the face shows.
#[component]
pub fn AccountMenu(person: &'static Person, is_collapsed: bool) -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: TRIGGER, aria_label: "Account: {person.name}",
                PersonAvatar { person, class: "size-6 text-[10px]" }
                if !is_collapsed {
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        "{person.name}"
                    }
                    ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                }
            }
            DropdownMenuContent { side: Side::Top, align: Align::Start, class: "w-60",
                AccountMenuItems { person }
            }
        }
    }
}
