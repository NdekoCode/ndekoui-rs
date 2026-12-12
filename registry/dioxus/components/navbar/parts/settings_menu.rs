use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SettingsIcon;
use ndekoui_dioxus::position::Align;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// A settings button that opens the settings sections.
#[component]
pub fn SettingsMenu() -> Element {
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "text-muted-foreground",
    ]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Open settings menu", SettingsIcon {} }
            DropdownMenuContent { align: Align::End, class: "max-w-64",
                DropdownMenuItem { "Appearance" }
                DropdownMenuItem { "Preferences" }
                DropdownMenuItem { "API settings" }
            }
        }
    }
}
