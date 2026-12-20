use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileTextIcon, GlobeIcon, HomeIcon, LayersIcon, UsersIcon};

use self::parts::ghost_select::{GhostSelect, GhostSelectOption};
use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use self::parts::theme_toggle::ThemeToggle;
use self::parts::use_active_link::use_active_link;
use self::parts::user_menu::UserMenu;

const LINKS: [NavLinkItem; 4] = [
    NavLinkItem {
        href: "#",
        label: "Dashboard",
        icon: Some(HomeIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Projects",
        icon: Some(LayersIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Documentation",
        icon: Some(FileTextIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Team",
        icon: Some(UsersIcon),
    },
];

const LANGUAGES: [GhostSelectOption; 5] = [
    GhostSelectOption {
        value: "en",
        label: "En",
    },
    GhostSelectOption {
        value: "es",
        label: "Es",
    },
    GhostSelectOption {
        value: "fr",
        label: "Fr",
    },
    GhostSelectOption {
        value: "de",
        label: "De",
    },
    GhostSelectOption {
        value: "ja",
        label: "Ja",
    },
];

/// The logo and icon links named by a gliding tooltip, with a theme
/// toggle, a language picker and the account.
#[component]
pub fn Navbar06() -> Element {
    let (active_label, navigate) = use_active_link("Dashboard");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex flex-1 items-center gap-2",
                    MobileNav { class: "w-48",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            shows_icons: true,
                        }
                    }
                    div { class: "flex items-center gap-6",
                        LogoLink {}
                        NavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            display: NavLinkDisplay::Icon,
                            class: "max-md:hidden",
                        }
                    }
                }
                div { class: "flex items-center gap-1",
                    ThemeToggle {}
                    GhostSelect {
                        items: &LANGUAGES,
                        default_value: "en",
                        label: "Select language",
                        icon: rsx! {
                            GlobeIcon { class: "text-muted-foreground" }
                        },
                        value_class: "max-sm:hidden",
                    }
                    UserMenu {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
