use dioxus::prelude::*;

use crate::components::button::{Button, ButtonVariant};

use self::parts::expandable_search::ExpandableSearch;
use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavLink, MobileNavLinks, MobileNavSeparator};
use self::parts::nav_links::{NavLinkItem, NavLinks};
use self::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Products",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Categories",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Deals",
        icon: None,
    },
];

const CART_COUNT: usize = 2;

fn cart_label_of(count: usize) -> String {
    if count == 1 {
        return "Cart, 1 item".to_string();
    }
    format!("Cart, {count} items")
}

#[component]
fn CartCount(count: usize) -> Element {
    rsx! {
        span { class: "text-primary-foreground/60 text-xs tabular-nums", "{count}" }
    }
}

/// A shop's navbar: links, a search that widens from its button, sign-in
/// and the cart with its count.
#[component]
pub fn Navbar04() -> Element {
    let (active_label, navigate) = use_active_link("");
    let cart_label = cart_label_of(CART_COUNT);
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex flex-1 items-center gap-2",
                    MobileNav { class: "w-40",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                        }
                        MobileNavSeparator {}
                        ul { class: "flex flex-col",
                            li {
                                MobileNavLink { href: "#", "Sign in" }
                            }
                        }
                        Button {
                            aria_label: cart_label.clone(),
                            class: "mt-1 w-full",
                            href: "#",
                            "Cart"
                            CartCount { count: CART_COUNT }
                        }
                    }
                    div { class: "flex flex-1 items-center gap-6 max-md:justify-between",
                        LogoLink {}
                        NavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            class: "max-md:hidden",
                        }
                        ExpandableSearch {}
                    }
                }
                div { class: "flex items-center gap-2 max-md:hidden",
                    Button { variant: ButtonVariant::Ghost, href: "#", "Sign in" }
                    Button { aria_label: cart_label, href: "#",
                        "Cart"
                        CartCount { count: CART_COUNT }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
