use dioxus::prelude::*;

use crate::components::button::{Button, ButtonVariant};

use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkItem, NavLinks};
use self::parts::use_active_link::use_active_link;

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

/// A logo, links whose active pill slides from link to link, and sign-in
/// buttons.
#[component]
pub fn Navbar01() -> Element {
    let (active_label, navigate) = use_active_link("Home");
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
                div { class: "flex items-center gap-2",
                    Button { variant: ButtonVariant::Ghost, href: "#", "Sign in" }
                    Button { href: "#", "Get started" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
