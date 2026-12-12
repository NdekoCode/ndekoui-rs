use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookOpenIcon, Icon, IconProps, InfoIcon, LifeBuoyIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::navigation_menu::{
    NAVIGATION_MENU_TRIGGER_STYLE, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
};

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavHeading, MobileNavLink, MobileNavSeparator};

/// A link of a menu.
struct MenuEntry {
    href: &'static str,
    label: &'static str,
}

/// A feature link, with the line under its label.
struct Feature {
    entry: MenuEntry,
    description: &'static str,
}

/// An about link, with its icon.
struct AboutEntry {
    entry: MenuEntry,
    icon: Icon,
}

const FEATURES: [Feature; 3] = [
    Feature {
        entry: MenuEntry {
            href: "#",
            label: "Components",
        },
        description: "Browse all components in the library.",
    },
    Feature {
        entry: MenuEntry {
            href: "#",
            label: "Documentation",
        },
        description: "Learn how to use the library.",
    },
    Feature {
        entry: MenuEntry {
            href: "#",
            label: "Templates",
        },
        description: "Pre-built layouts for common use cases.",
    },
];

const PLANS: [MenuEntry; 4] = [
    MenuEntry {
        href: "#",
        label: "Starter",
    },
    MenuEntry {
        href: "#",
        label: "Team",
    },
    MenuEntry {
        href: "#",
        label: "Business",
    },
    MenuEntry {
        href: "#",
        label: "Enterprise",
    },
];

const ABOUT: [AboutEntry; 3] = [
    AboutEntry {
        entry: MenuEntry {
            href: "#",
            label: "Getting started",
        },
        icon: BookOpenIcon,
    },
    AboutEntry {
        entry: MenuEntry {
            href: "#",
            label: "Tutorials",
        },
        icon: LifeBuoyIcon,
    },
    AboutEntry {
        entry: MenuEntry {
            href: "#",
            label: "About us",
        },
        icon: InfoIcon,
    },
];

fn entry_of_feature(feature: &'static Feature) -> &'static MenuEntry {
    &feature.entry
}

fn entry_of_about(about: &'static AboutEntry) -> &'static MenuEntry {
    &about.entry
}

/// A titled group of links in the mobile menu.
#[component]
fn MobileSection(title: &'static str, entries: Vec<&'static MenuEntry>) -> impl IntoView {
    let links = entries.into_iter().map(|entry| {
        view! {
            <li>
                <MobileNavLink href=entry.href>{entry.label}</MobileNavLink>
            </li>
        }
    });
    let links = links.collect_view();
    view! {
        <MobileNavSeparator />
        <MobileNavHeading>{title}</MobileNavHeading>
        <ul class="flex flex-col">{links}</ul>
    }
}

fn feature_link_of(feature: &'static Feature) -> impl IntoView + use<> {
    view! {
        <li>
            <NavigationMenuLink attr:href=feature.entry.href close_on_click=true>
                <span class="font-medium">{feature.entry.label}</span>
                <span class="text-muted-foreground line-clamp-2 text-xs">{feature.description}</span>
            </NavigationMenuLink>
        </li>
    }
}

fn plan_link_of(plan: &'static MenuEntry) -> impl IntoView + use<> {
    view! {
        <li>
            <NavigationMenuLink attr:href=plan.href close_on_click=true class="py-2">
                {plan.label}
            </NavigationMenuLink>
        </li>
    }
}

fn about_link_of(about: &'static AboutEntry) -> impl IntoView + use<> {
    let glyph = (about.icon)(
        IconProps::builder()
            .class("text-muted-foreground size-4")
            .build(),
    );
    view! {
        <li>
            <NavigationMenuLink
                attr:href=about.entry.href
                close_on_click=true
                class="flex-row items-center gap-2.5 py-2"
            >
                {glyph}
                {about.entry.label}
            </NavigationMenuLink>
        </li>
    }
}

/// A logo and a menu whose items open panels of links, folded into one
/// sectioned menu on small screens.
#[component]
pub fn Navbar02() -> impl IntoView {
    let top_link = cn(&[
        NAVIGATION_MENU_TRIGGER_STYLE,
        "flex-row py-0 data-active:bg-transparent",
    ]);
    let features = move || {
        let features = FEATURES.iter().map(feature_link_of);
        features.collect_view()
    };
    let plans = move || {
        let plans = PLANS.iter().map(plan_link_of);
        plans.collect_view()
    };
    let about = move || {
        let about = ABOUT.iter().map(about_link_of);
        about.collect_view()
    };
    let feature_entries = move || {
        let entries = FEATURES.iter().map(entry_of_feature);
        entries.collect::<Vec<_>>()
    };
    let plan_entries = move || PLANS.iter().collect::<Vec<_>>();
    let about_entries = move || {
        let entries = ABOUT.iter().map(entry_of_about);
        entries.collect::<Vec<_>>()
    };
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <div class="flex items-center gap-2">
                    <MobileNav class="w-56">
                        <ul class="flex flex-col">
                            <li>
                                <MobileNavLink href="#">"Home"</MobileNavLink>
                            </li>
                        </ul>
                        <MobileSection title="Features" entries=feature_entries() />
                        <MobileSection title="Pricing" entries=plan_entries() />
                        <MobileSection title="About" entries=about_entries() />
                    </MobileNav>
                    <div class="flex items-center gap-6">
                        <LogoLink />
                        <NavigationMenu attr:aria-label="Main" class="max-md:hidden">
                            <NavigationMenuList>
                                <NavigationMenuItem>
                                    <NavigationMenuLink attr:href="#" class=top_link>
                                        "Home"
                                    </NavigationMenuLink>
                                </NavigationMenuItem>
                                <NavigationMenuItem>
                                    <NavigationMenuTrigger>"Features"</NavigationMenuTrigger>
                                    <NavigationMenuContent class="sm:min-w-72">
                                        <ul class="flex flex-col">{features}</ul>
                                    </NavigationMenuContent>
                                </NavigationMenuItem>
                                <NavigationMenuItem>
                                    <NavigationMenuTrigger>"Pricing"</NavigationMenuTrigger>
                                    <NavigationMenuContent class="sm:min-w-48">
                                        <ul class="flex flex-col">{plans}</ul>
                                    </NavigationMenuContent>
                                </NavigationMenuItem>
                                <NavigationMenuItem>
                                    <NavigationMenuTrigger>"About"</NavigationMenuTrigger>
                                    <NavigationMenuContent class="sm:min-w-48">
                                        <ul class="flex flex-col">{about}</ul>
                                    </NavigationMenuContent>
                                </NavigationMenuItem>
                            </NavigationMenuList>
                        </NavigationMenu>
                    </div>
                </div>
                <div class="flex items-center gap-2">
                    <Button variant=ButtonVariant::Ghost href="#">
                        "Sign in"
                    </Button>
                    <Button href="#">"Get started"</Button>
                </div>
            </div>
        </header>
    }
}
