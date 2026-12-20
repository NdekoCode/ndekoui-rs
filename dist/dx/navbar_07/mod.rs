use dioxus::prelude::*;
use ndekoui_dioxus::menu::MenuLinkItem;

use crate::components::recipes::MENU_ITEM;
use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbSeparator,
};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

use self::parts::ghost_select::{GhostSelect, GhostSelectOption};
use self::parts::logo::Logo;
use self::parts::notification_menu::NotificationMenu;
use self::parts::user_menu::UserMenu;

const PARENT_PAGES: [&str; 2] = ["Personal account", "Projects"];

const PROJECTS: [GhostSelectOption; 2] = [
    GhostSelectOption {
        value: "main",
        label: "Main project",
    },
    GhostSelectOption {
        value: "side",
        label: "Side project",
    },
];

const MENU_TRIGGER: &str = "hover:text-foreground focus-visible:ring-ring/50 data-popup-open:text-foreground flex rounded-sm outline-none transition-colors focus-visible:ring-[3px]";

/// A breadcrumb from the logo to a project picked in place, with
/// notifications and the account.
#[component]
pub fn Navbar07() -> Element {
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem {
                            BreadcrumbLink {
                                href: "#",
                                aria_label: "Home",
                                class: "text-foreground flex rounded-[9px]",
                                Logo {}
                            }
                        }
                        BreadcrumbSeparator { "/" }
                        BreadcrumbItem { class: "md:hidden",
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    aria_label: "Show parent pages",
                                    class: MENU_TRIGGER,
                                    BreadcrumbEllipsis {}
                                }
                                DropdownMenuContent {
                                    for page in PARENT_PAGES.into_iter() {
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
                        BreadcrumbItem { class: "max-md:hidden",
                            BreadcrumbLink { href: "#", "Personal account" }
                        }
                        BreadcrumbSeparator { class: "max-md:hidden", "/" }
                        BreadcrumbItem { class: "max-md:hidden",
                            BreadcrumbLink { href: "#", "Projects" }
                        }
                        BreadcrumbSeparator { "/" }
                        BreadcrumbItem {
                            GhostSelect {
                                items: &PROJECTS,
                                default_value: "main",
                                label: "Select project",
                                class: "px-1.5",
                            }
                        }
                    }
                }
                div { class: "flex items-center gap-4",
                    NotificationMenu {}
                    UserMenu {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
