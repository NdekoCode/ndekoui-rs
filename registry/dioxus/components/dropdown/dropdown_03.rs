use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// Each action leads with a muted icon.
#[component]
pub fn Dropdown03() -> Element {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Layer options"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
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
        }
    }
}
