use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookIcon, InfoIcon, LifeBuoyIcon, MessageCircleMoreIcon};
use ndekoui_dioxus::menu::MenuLinkItem;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuTrigger,
};

/// Links to documentation, support and contact.
#[component]
pub fn Dropdown13() -> Element {
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class, aria_label: "Get help", InfoIcon {
            } }
            DropdownMenuContent {
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Need help?" }
                    MenuLinkItem { href: "#", close_on_click: true, class: MENU_ITEM,
                        BookIcon {
                        }
                        "Documentation"
                    }
                    MenuLinkItem { href: "#", close_on_click: true, class: MENU_ITEM,
                        LifeBuoyIcon {
                        }
                        "Support"
                    }
                    MenuLinkItem { href: "#", close_on_click: true, class: MENU_ITEM,
                        MessageCircleMoreIcon {
                        }
                        "Contact us"
                    }
                }
            }
        }
    }
}
