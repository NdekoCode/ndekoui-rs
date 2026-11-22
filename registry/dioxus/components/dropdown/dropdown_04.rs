use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon, TrashIcon,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

/// Actions in groups split by hairlines, delete last on its own.
#[component]
pub fn Dropdown04() -> Element {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Frame options"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
                DropdownMenuGroup {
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
