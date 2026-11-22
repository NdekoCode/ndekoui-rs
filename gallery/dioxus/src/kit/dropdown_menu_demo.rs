//! The dropdown menu's demo, as `DropdownMenuDemo` in
//! `app/kit/_demos/actions-demos.tsx` draws it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CopyIcon, EllipsisIcon, LinkIcon, PencilIcon, TrashIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};

/// A project's actions behind an icon button: plain items, a submenu, a
/// setting, a choice of order and a destructive action.
#[component]
pub fn DropdownMenuDemo() -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Project actions",
                EllipsisIcon {}
            }
            DropdownMenuContent { class: "w-56",
                DropdownMenuItem {
                    PencilIcon {}
                    "Rename"
                    DropdownMenuShortcut { "R" }
                }
                DropdownMenuItem {
                    CopyIcon {}
                    "Duplicate"
                }
                DropdownMenuItem {
                    LinkIcon {}
                    "Copy link"
                }
                DropdownMenuSub {
                    DropdownMenuSubTrigger { "Move to" }
                    DropdownMenuSubContent {
                        DropdownMenuItem { "Design" }
                        DropdownMenuItem { "Engineering" }
                        DropdownMenuItem { "Marketing" }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuCheckboxItem { default_checked: true, "Show completed tasks" }
                DropdownMenuSeparator {}
                DropdownMenuLabel { "Sort by" }
                DropdownMenuRadioGroup { default_value: "updated",
                    DropdownMenuRadioItem { value: "updated", "Last updated" }
                    DropdownMenuRadioItem { value: "name", "Name" }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                    TrashIcon {}
                    "Delete project"
                }
            }
        }
    }
}

/// Draws the demo on its tile and its page.
pub fn render() -> Element {
    rsx! {
        DropdownMenuDemo {}
    }
}
