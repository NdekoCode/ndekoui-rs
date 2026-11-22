use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CircleUserRoundIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

/// Shows who is signed in above the account actions.
#[component]
pub fn Dropdown10() -> Element {
    let class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Icon)]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class, aria_label: "Open account menu", CircleUserRoundIcon {
            } }
            DropdownMenuContent { class: "max-w-64",
                DropdownMenuLabel { class: "flex flex-col gap-0.5",
                    "Signed in as"
                    span { class: "text-foreground truncate font-normal", "keith.kennedy@example.com" }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuItem { "Profile" }
                    DropdownMenuItem { "Settings" }
                    DropdownMenuItem { "Billing" }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuItem { "Log out" }
            }
        }
    }
}
