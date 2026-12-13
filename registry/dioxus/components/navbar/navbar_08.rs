use dioxus::prelude::*;

use crate::components::ui::kbd::Kbd;

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkItem, NavLinks};
use super::parts::notification_menu::NotificationMenu;
use super::parts::search_field::SearchField;
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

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

/// A logo, a centred search with its shortcut, notifications and the
/// account, with the links on a second row.
#[component]
pub fn Navbar08() -> Element {
    let (active_label, navigate) = use_active_link("Home");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex flex-1 items-center gap-2",
                    MobileNav { class: "w-36",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                        }
                    }
                    LogoLink {}
                }
                div { class: "grow",
                    SearchField {
                        container_class: "mx-auto w-full max-w-xs",
                        end: rsx! {
                            Kbd { "⌘K" }
                        },
                    }
                }
                div { class: "flex flex-1 items-center justify-end gap-2",
                    NotificationMenu {}
                    UserMenu {}
                }
            }
            div { class: "pb-3 max-md:hidden",
                NavLinks {
                    links: &LINKS,
                    active_label: active_label(),
                    on_navigate: navigate,
                    class: "-ms-3",
                }
            }
        }
    }
}
