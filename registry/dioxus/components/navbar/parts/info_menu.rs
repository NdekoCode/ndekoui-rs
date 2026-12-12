use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookIcon, InfoIcon, LifeBuoyIcon, MessageCircleMoreIcon};
use ndekoui_dioxus::menu::MenuLinkItem;
use ndekoui_dioxus::position::Align;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuTrigger,
};

/// A help button that opens links to the documentation, support and
/// contact.
#[component]
pub fn InfoMenu() -> Element {
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "text-muted-foreground",
    ]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Open help menu", InfoIcon {} }
            DropdownMenuContent { align: Align::End,
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Need help?" }
                    MenuLinkItem { href: "#", close_on_click: true, class: MENU_ITEM,
                        BookIcon {}
                        "Documentation"
                    }
                    MenuLinkItem { href: "#", close_on_click: true, class: MENU_ITEM,
                        LifeBuoyIcon {}
                        "Support"
                    }
                    MenuLinkItem { href: "#", close_on_click: true, class: MENU_ITEM,
                        MessageCircleMoreIcon {}
                        "Contact us"
                    }
                }
            }
        }
    }
}
