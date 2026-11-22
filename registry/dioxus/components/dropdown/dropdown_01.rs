use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::EllipsisIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// A ghost icon button that opens four plain actions.
#[component]
pub fn Dropdown01() -> Element {
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class, aria_label: "More actions", EllipsisIcon {
            } }
            DropdownMenuContent {
                DropdownMenuItem { "Rename" }
                DropdownMenuItem { "Duplicate" }
                DropdownMenuItem { "Copy link" }
                DropdownMenuItem { "Archive" }
            }
        }
    }
}
