use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
    DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

#[component]
fn Shortcut(keys: &'static [&'static str]) -> Element {
    rsx! {
        DropdownMenuShortcut {
            KbdGroup {
                for key in keys.iter().copied() {
                    Kbd { key: "{key}", "{key}" }
                }
            }
        }
    }
}

/// Grouped actions with keyboard shortcuts and a submenu.
#[component]
pub fn Dropdown08() -> Element {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let keys = &["⌘", "E"];
    let keys_2 = &["⌘", "D"];
    let keys_3 = &["⌘", "A"];
    let keys_4 = &["⌘", "⌫"];
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Options"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
                DropdownMenuGroup {
                    DropdownMenuItem {
                        "Edit"
                        Shortcut { keys }
                    }
                    DropdownMenuItem {
                        "Duplicate"
                        Shortcut { keys: keys_2 }
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuItem {
                        "Archive"
                        Shortcut { keys: keys_3 }
                    }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { "More" }
                        DropdownMenuSubContent {
                            DropdownMenuItem { "Move to project" }
                            DropdownMenuItem { "Move to folder" }
                            DropdownMenuSeparator {
                            }
                            DropdownMenuItem { "Advanced options" }
                        }
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuItem { "Share" }
                    DropdownMenuItem { "Add to favorites" }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                    "Delete"
                    Shortcut { keys: keys_4 }
                }
            }
        }
    }
}
