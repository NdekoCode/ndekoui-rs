use dioxus::prelude::*;

use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbSeparator,
};

use self::parts::ghost_select::{GhostSelect, GhostSelectOption};
use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkItem, NavLinks};
use self::parts::settings_menu::SettingsMenu;
use self::parts::use_active_link::use_active_link;
use self::parts::user_menu::UserMenu;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Dashboard",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Docs",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "API reference",
        icon: None,
    },
];

const ACCOUNT_TYPES: [GhostSelectOption; 3] = [
    GhostSelectOption {
        value: "personal",
        label: "Personal",
    },
    GhostSelectOption {
        value: "team",
        label: "Team",
    },
    GhostSelectOption {
        value: "business",
        label: "Business",
    },
];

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

/// An account type and a project picked in place, the links, settings and
/// the account.
#[component]
pub fn Navbar13() -> Element {
    let (active_label, navigate) = use_active_link("");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex items-center gap-2",
                    MobileNav { class: "w-40",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                        }
                    }
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                GhostSelect {
                                    items: &ACCOUNT_TYPES,
                                    default_value: "personal",
                                    label: "Select account type",
                                    class: "px-1.5",
                                }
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
                }
                div { class: "flex items-center gap-4",
                    div { class: "flex items-center gap-2",
                        NavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            class: "max-md:hidden",
                        }
                        SettingsMenu {}
                    }
                    UserMenu {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
