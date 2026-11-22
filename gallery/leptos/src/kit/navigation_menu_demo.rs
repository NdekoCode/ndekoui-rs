//! The navigation menu demo, as `app/kit/_demos/navigation-live.tsx` draws
//! it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::cn;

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
pub fn NavigationMenuDemo() -> impl IntoView {
    view! {
        <NavigationMenu attr:aria-label="Product">
            <NavigationMenuList>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Product"</NavigationMenuTrigger>
                    <NavigationMenuContent class="sm:min-w-80">
                        <ul class="flex flex-col">
                            {PRODUCT_LINKS
                                .iter()
                                .map(|link| {
                                    view! {
                                        <li>
                                            <NavigationMenuLink attr:href=link.href close_on_click=true>
                                                <span class="font-medium">{link.label}</span>
                                                <span class="text-muted-foreground text-xs">
                                                    {link.description}
                                                </span>
                                            </NavigationMenuLink>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>"Resources"</NavigationMenuTrigger>
                    <NavigationMenuContent class="sm:min-w-48">
                        <ul class="flex flex-col">
                            {RESOURCE_LINKS
                                .iter()
                                .map(|(href, label)| {
                                    view! {
                                        <li>
                                            <NavigationMenuLink
                                                attr:href=*href
                                                close_on_click=true
                                                class="py-2"
                                            >
                                                {*label}
                                            </NavigationMenuLink>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuLink attr:href="#nav-pricing" class=top_link()>
                        "Pricing"
                    </NavigationMenuLink>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <NavigationMenuDemo /> }.into_any()
}
