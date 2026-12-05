use dioxus::prelude::*;
use ndekoui_dioxus::menu::MenuLinkItem;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

const HIDDEN_PAGES: [&str; 3] = ["Documentation", "Themes", "GitHub"];

const MENU_TRIGGER: &str = "hover:text-foreground focus-visible:ring-ring/50 data-popup-open:text-foreground flex rounded-sm outline-none transition-colors focus-visible:ring-[3px]";

/// A trail whose middle pages fold into a menu behind an ellipsis.
#[component]
pub fn Breadcrumb01() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", "Home" }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    DropdownMenu {
                        DropdownMenuTrigger {
                            aria_label: "Show hidden pages",
                            class: MENU_TRIGGER,
                            BreadcrumbEllipsis {
                            }
                        }
                        DropdownMenuContent {
                            for page in HIDDEN_PAGES.into_iter() {
                                MenuLinkItem {
                                    key: "{page}",
                                    href: "#",
                                    close_on_click: true,
                                    class: MENU_ITEM,
                                    "{page}"
                                }
                            }
                        }
                    }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", "Components" }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}
