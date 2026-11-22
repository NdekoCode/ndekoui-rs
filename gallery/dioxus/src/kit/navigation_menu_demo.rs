//! The navigation menu demo, as `app/kit/_demos/navigation-live.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::navigation_menu::{
    NAVIGATION_MENU_TRIGGER_STYLE, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
};

/// A link of the product panel.
struct ProductLink {
    href: &'static str,
    label: &'static str,
    description: &'static str,
}

const PRODUCT_LINKS: [ProductLink; 3] = [
    ProductLink {
        href: "#nav-boards",
        label: "Boards",
        description: "Plan work in columns you drag cards across.",
    },
    ProductLink {
        href: "#nav-docs",
        label: "Docs",
        description: "Specs and notes next to the tasks they explain.",
    },
    ProductLink {
        href: "#nav-automations",
        label: "Automations",
        description: "Rules that move, assign and remind for you.",
    },
];

/// A link of the resources panel: its address and its label.
const RESOURCE_LINKS: [(&str, &str); 3] = [
    ("#nav-guides", "Guides"),
    ("#nav-changelog", "Changelog"),
    ("#nav-status", "Status"),
];

fn top_link() -> String {
    cn(&[
        NAVIGATION_MENU_TRIGGER_STYLE,
        "flex-row py-0 data-active:bg-transparent",
    ])
}

/// A product menu with two panels and a plain link.
#[component]
pub fn NavigationMenuDemo() -> Element {
    rsx! {
        NavigationMenu { "aria-label": "Product",
            NavigationMenuList {
                NavigationMenuItem {
                    NavigationMenuTrigger { "Product" }
                    NavigationMenuContent { class: "sm:min-w-80",
                        ul { class: "flex flex-col",
                            for link in PRODUCT_LINKS.iter() {
                                li { key: "{link.href}",
                                    NavigationMenuLink { href: link.href, close_on_click: true,
                                        span { class: "font-medium", "{link.label}" }
                                        span { class: "text-muted-foreground text-xs",
                                            "{link.description}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                NavigationMenuItem {
                    NavigationMenuTrigger { "Resources" }
                    NavigationMenuContent { class: "sm:min-w-48",
                        ul { class: "flex flex-col",
                            for (href , label) in RESOURCE_LINKS.iter() {
                                li { key: "{href}",
                                    NavigationMenuLink {
                                        href: *href,
                                        close_on_click: true,
                                        class: "py-2",
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
                NavigationMenuItem {
                    NavigationMenuLink { href: "#nav-pricing", class: top_link(), "Pricing" }
                }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        NavigationMenuDemo {}
    }
}
