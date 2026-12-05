use dioxus::prelude::*;
use ndekoui_dioxus::icons::FoldersIcon;
use ndekoui_dioxus::menu::MenuLinkItem;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

const HIDDEN_PAGES: [&str; 3] = ["Documentation", "Themes", "GitHub"];

const MENU_TRIGGER: &str = "hover:text-foreground focus-visible:ring-ring/50 data-popup-open:text-foreground flex size-5 items-center justify-center rounded-sm outline-none transition-colors focus-visible:ring-[3px]";

/// A folder icon that opens the pages hidden from the trail.
#[component]
pub fn Breadcrumb02() -> Element {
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
                            aria_label: "Show hidden folders",
                            class: MENU_TRIGGER,
                            FoldersIcon { class: "size-4" }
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
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}
