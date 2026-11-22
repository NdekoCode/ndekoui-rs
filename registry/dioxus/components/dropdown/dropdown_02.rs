use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// The menu takes at least the width of the button that opens it.
#[component]
pub fn Dropdown02() -> Element {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Export 1,284 contacts"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent { class: "min-w-(--anchor-width)",
                DropdownMenuItem { "CSV file" }
                DropdownMenuItem { "Excel workbook" }
                DropdownMenuItem { "vCard file" }
                DropdownMenuItem { "Plain text" }
            }
        }
    }
}
