use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, CommandIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon,
};
use ndekoui_dioxus::position::{Align, Side};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::PageId;

const TRIGGER: &str = "flex h-9 w-full min-w-0 items-center gap-2 rounded-md px-1.5 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// Who is signed in, then the account's pages and the way out.
#[component]
fn AccountMenuItems(name: String, role: String, on_open_settings: EventHandler<PageId>) -> Element {
    let seed = name.clone();
    rsx! {
        div { class: "flex items-center gap-2.5 px-2 py-2",
            Avatar { seed }
            div { class: "min-w-0",
                p { class: "truncate text-[13px] font-medium", "{name}" }
                p { class: "text-muted-foreground truncate text-xs", "{role}" }
            }
        }
        DropdownMenuSeparator {}
        DropdownMenuItem { onclick: move |_| on_open_settings.call(PageId::SettingsProfile),
            UserIcon {}
            "Profile"
        }
        DropdownMenuItem { onclick: move |_| on_open_settings.call(PageId::SettingsPreferences),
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

/// The signed-in person at the foot of the sidebar, opening their account menu. The name and
/// the title follow the profile settings.
#[component]
pub fn AccountMenu(name: String, role: String, on_open_settings: EventHandler<PageId>) -> Element {
    let seed = name.clone();
    let shown_name = name.clone();
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: TRIGGER, aria_label: "Account: {name}",
                Avatar { class: "size-6 text-[10px]", seed }
                span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{name}" }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { side: Side::Top, align: Align::Start, class: "w-60",
                AccountMenuItems { name: shown_name, role, on_open_settings }
            }
        }
    }
}
