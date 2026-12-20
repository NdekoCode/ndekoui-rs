use dioxus::prelude::*;

use self::parts::info_menu::InfoMenu;
use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkItem, NavLinks};
use self::parts::notification_menu::NotificationMenu;
use self::parts::use_active_link::use_active_link;
use self::parts::user_menu::UserMenu;

const LINKS: [NavLinkItem; 4] = [
    NavLinkItem {
        href: "#",
        label: "Home",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Features",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Pricing",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "About",
        icon: None,
    },
];

/// A logo, links whose active pill slides from link to link, help,
/// notifications and the account.
#[component]
pub fn Navbar05() -> Element {
    let (active_label, navigate) = use_active_link("");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex items-center gap-2",
                    MobileNav { class: "w-36",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                        }
                    }
                    div { class: "flex items-center gap-6",
                        LogoLink {}
                        NavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            class: "max-md:hidden",
                        }
                    }
                }
                div { class: "flex items-center gap-4",
                    div { class: "flex items-center gap-1",
                        InfoMenu {}
                        NotificationMenu {}
                    }
                    UserMenu {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
