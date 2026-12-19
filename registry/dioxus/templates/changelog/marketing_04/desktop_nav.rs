use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, IconProps};

use crate::components::ui::navigation_menu::{
    NAVIGATION_MENU_TRIGGER_STYLE, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
};

use super::data::{FEATURED_GUIDE, MenuLink, PRODUCT_LINKS, RESOURCE_LINKS, SOLUTION_GROUPS};

impl PartialEq for MenuLink {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn is_current_link(link: &MenuLink) -> bool {
    link.is_current
}

/// The Resources trigger reads as current when one of its links is the
/// page shown.
fn resources_trigger_class() -> &'static str {
    let holds_current_page = RESOURCE_LINKS.iter().any(is_current_link);
    if holds_current_page {
        return "text-foreground";
    }
    ""
}

#[component]
fn IconLink(link: &'static MenuLink) -> Element {
    rsx! {
        NavigationMenuLink {
            href: "{link.href}",
            active: link.is_current,
            close_on_click: true,
            class: "flex-row items-start gap-3",
            span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                {(link.icon)(IconProps::default())}
            }
            span { class: "flex flex-col gap-0.5",
                span { class: "text-foreground font-medium", "{link.title}" }
                span { class: "text-muted-foreground text-xs", "{link.description}" }
            }
        }
    }
}

#[component]
fn ProductPanel() -> Element {
    rsx! {
        ul { class: "grid gap-1 sm:w-[34rem] sm:grid-cols-2",
            for link in PRODUCT_LINKS.iter() {
                li { key: "{link.title}",
                    IconLink { link }
                }
            }
        }
    }
}

#[component]
fn SolutionsPanel() -> Element {
    rsx! {
        div { class: "grid gap-4 p-1 sm:w-[24rem] sm:grid-cols-2",
            for group in SOLUTION_GROUPS.iter() {
                div { key: "{group.label}", class: "flex flex-col gap-1",
                    p { class: "text-muted-foreground px-2.5 pt-1.5 text-xs font-medium",
                        "{group.label}"
                    }
                    ul { class: "flex flex-col",
                        for link in group.links.iter() {
                            li { key: "{link.title}",
                                NavigationMenuLink {
                                    href: "{link.href}",
                                    class: "text-foreground py-2",
                                    "{link.title}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ResourcesPanel() -> Element {
    rsx! {
        div { class: "grid gap-2 sm:w-[38rem] sm:grid-cols-[minmax(0,1fr)_15rem]",
            ul { class: "flex flex-col gap-1",
                for link in RESOURCE_LINKS.iter() {
                    li { key: "{link.title}",
                        IconLink { link }
                    }
                }
            }
            NavigationMenuLink {
                href: FEATURED_GUIDE.href,
                class: "group/guide p-0 transition-[scale] duration-150 ease-(--ease-out-strong) hover:bg-transparent active:scale-[0.97]",
                span { class: "bg-foreground/[0.03] group-hover/guide:bg-foreground/[0.05] flex h-full flex-col justify-between gap-6 rounded-lg p-4 transition-colors",
                    span { class: "flex flex-col gap-1.5",
                        span { class: "text-primary-ink text-xs font-medium", "{FEATURED_GUIDE.label}" }
                        span { class: "text-foreground text-sm font-medium text-balance",
                            "{FEATURED_GUIDE.title}"
                        }
                        span { class: "text-muted-foreground text-xs", "{FEATURED_GUIDE.description}" }
                    }
                    span { class: "text-primary-ink inline-flex items-center gap-1 text-xs font-medium",
                        "Read the guide"
                        ArrowRightIcon { class: "size-3.5" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DesktopNav() -> Element {
    let class = cn(&[NAVIGATION_MENU_TRIGGER_STYLE, "flex-row py-0"]);
    rsx! {
        NavigationMenu { class: "hidden md:block",
            NavigationMenuList {
                NavigationMenuItem { value: "product",
                    NavigationMenuTrigger { "Product" }
                    NavigationMenuContent { ProductPanel {
                    } }
                }
                NavigationMenuItem { value: "solutions",
                    NavigationMenuTrigger { "Solutions" }
                    NavigationMenuContent { SolutionsPanel {
                    } }
                }
                NavigationMenuItem { value: "resources",
                    NavigationMenuTrigger { class: resources_trigger_class(), "Resources" }
                    NavigationMenuContent { ResourcesPanel {
                    } }
                }
                NavigationMenuItem {
                    NavigationMenuLink { href: "#", class, "Pricing" }
                }
            }
        }
    }
}
