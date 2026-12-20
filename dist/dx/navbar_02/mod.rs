use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookOpenIcon, Icon, IconProps, InfoIcon, LifeBuoyIcon};

use crate::components::button::{Button, ButtonVariant};
use crate::components::navigation_menu::{
    NAVIGATION_MENU_TRIGGER_STYLE, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
};

use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavHeading, MobileNavLink, MobileNavSeparator};

/// A link of a menu.
#[derive(PartialEq)]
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

/// The icon before an about link's label.
fn about_icon_of(icon: Icon) -> Element {
    icon(IconProps {
        class: Some("text-muted-foreground size-4".to_string()),
        ..IconProps::default()
    })
}

/// A titled group of links in the mobile menu.
#[component]
fn MobileSection(title: &'static str, entries: Vec<&'static MenuEntry>) -> Element {
    rsx! {
        MobileNavSeparator {}
        MobileNavHeading { "{title}" }
        ul { class: "flex flex-col",
            for entry in entries {
                li { key: "{entry.label}",
                    MobileNavLink { href: entry.href, "{entry.label}" }
                }
            }
        }
    }
}

/// A logo and a menu whose items open panels of links, folded into one
/// sectioned menu on small screens.
#[component]
pub fn Navbar02() -> Element {
    let top_link = cn(&[
        NAVIGATION_MENU_TRIGGER_STYLE,
        "flex-row py-0 data-active:bg-transparent",
    ]);
    let feature_entries = FEATURES.iter().map(entry_of_feature);
    let feature_entries = feature_entries.collect::<Vec<_>>();
    let plan_entries = PLANS.iter().collect::<Vec<_>>();
    let about_entries = ABOUT.iter().map(entry_of_about);
    let about_entries = about_entries.collect::<Vec<_>>();
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex items-center gap-2",
                    MobileNav { class: "w-56",
                        ul { class: "flex flex-col",
                            li {
                                MobileNavLink { href: "#", "Home" }
                            }
                        }
                        MobileSection { title: "Features", entries: feature_entries }
                        MobileSection { title: "Pricing", entries: plan_entries }
                        MobileSection { title: "About", entries: about_entries }
                    }
                    div { class: "flex items-center gap-6",
                        LogoLink {}
                        NavigationMenu { aria_label: "Main", class: "max-md:hidden",
                            NavigationMenuList {
                                NavigationMenuItem {
                                    NavigationMenuLink { href: "#", class: top_link, "Home" }
                                }
                                NavigationMenuItem {
                                    NavigationMenuTrigger { "Features" }
                                    NavigationMenuContent { class: "sm:min-w-72",
                                        ul { class: "flex flex-col",
                                            for feature in FEATURES.iter() {
                                                li { key: "{feature.entry.label}",
                                                    NavigationMenuLink {
                                                        href: feature.entry.href,
                                                        close_on_click: true,
                                                        span { class: "font-medium",
                                                            "{feature.entry.label}"
                                                        }
                                                        span { class: "text-muted-foreground line-clamp-2 text-xs",
                                                            "{feature.description}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                NavigationMenuItem {
                                    NavigationMenuTrigger { "Pricing" }
                                    NavigationMenuContent { class: "sm:min-w-48",
                                        ul { class: "flex flex-col",
                                            for plan in PLANS.iter() {
                                                li { key: "{plan.label}",
                                                    NavigationMenuLink {
                                                        href: plan.href,
                                                        close_on_click: true,
                                                        class: "py-2",
                                                        "{plan.label}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                NavigationMenuItem {
                                    NavigationMenuTrigger { "About" }
                                    NavigationMenuContent { class: "sm:min-w-48",
                                        ul { class: "flex flex-col",
                                            for about in ABOUT.iter() {
                                                li { key: "{about.entry.label}",
                                                    NavigationMenuLink {
                                                        href: about.entry.href,
                                                        close_on_click: true,
                                                        class: "flex-row items-center gap-2.5 py-2",
                                                        {about_icon_of(about.icon)}
                                                        "{about.entry.label}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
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
