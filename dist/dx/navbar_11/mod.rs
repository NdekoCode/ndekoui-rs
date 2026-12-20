use dioxus::prelude::*;
use ndekoui_dioxus::icons::{HouseIcon, InboxIcon, ZapIcon};

use self::parts::expandable_search::ExpandableSearch;
use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use self::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Home",
        icon: Some(HouseIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Inbox",
        icon: Some(InboxIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Insights",
        icon: Some(ZapIcon),
    },
];

/// The logo, centred links with icons and a search that widens from its
/// button.
#[component]
pub fn Navbar11() -> Element {
    let (active_label, navigate) = use_active_link("Home");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex flex-1 items-center gap-2",
                    MobileNav { class: "w-40",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            shows_icons: true,
                        }
                    }
                    LogoLink {}
                }
                NavLinks {
                    links: &LINKS,
                    active_label: active_label(),
                    on_navigate: navigate,
                    display: NavLinkDisplay::IconLabel,
                    class: "max-md:hidden",
                }
                div { class: "flex flex-1 items-center justify-end gap-2", ExpandableSearch {} }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
