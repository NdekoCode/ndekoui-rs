use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon, TrashIcon,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

/// Each group of actions opens with a short label.
#[component]
pub fn Dropdown05() -> Element {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Component"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Selection" }
                    DropdownMenuItem {
                        CopyPlusIcon {
                        }
                        "Copy"
                    }
                    DropdownMenuItem {
                        BoltIcon {
                        }
                        "Edit"
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Layers" }
                    DropdownMenuItem {
                        Layers2Icon {
                        }
                        "Group"
                    }
                    DropdownMenuItem {
                        FilesIcon {
                        }
                        "Clone"
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                    TrashIcon {
                    }
                    "Delete"
                }
            }
        }
    }
}
