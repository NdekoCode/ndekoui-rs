use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ClockIcon, PowerIcon, PowerOffIcon, ZapIcon};
use ndekoui_dioxus::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

use crate::components::badge::{Badge, BadgeVariant};

use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavIndicator, NavLinkItem, NavLinks};
use self::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Overview",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Graphs",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Backups",
        icon: None,
    },
];

const POWER_TRACK: &str = concat!(
    "group/power inline-flex h-7 w-12 shrink-0 cursor-pointer items-center rounded-full bg-foreground/15 p-0.5 outline-none ",
    "transition-colors duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] focus-visible:ring-ring/25 ",
    "data-checked:bg-primary dark:bg-foreground/20",
);

const POWER_THUMB: &str = concat!(
    "relative flex size-6 items-center justify-center rounded-full bg-white ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.2),0_0_0_var(--hairline)_rgb(0_0_0/0.04)] ",
    "transition-[translate] duration-200 ease-(--ease-out-strong) data-checked:translate-x-5",
);

const POWER_GLYPH: &str =
    "absolute size-3.5 transition-[opacity,scale] duration-150 ease-(--ease-out-strong)";

/// A server dashboard bar: links underlined as they are followed, status
/// badges and a power switch whose thumb swaps its icon.
#[component]
pub fn Navbar20() -> Element {
    let (active_label, navigate) = use_active_link("Overview");
    let off_class = cn(&[
        POWER_GLYPH,
        "text-muted-foreground group-data-checked/power:scale-75 group-data-checked/power:opacity-0",
    ]);
    let on_class = cn(&[
        POWER_GLYPH,
        "text-primary-ink scale-75 opacity-0 group-data-checked/power:scale-100 group-data-checked/power:opacity-100",
    ]);
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 justify-between gap-4",
                div { class: "flex gap-2",
                    div { class: "flex items-center md:hidden",
                        MobileNav { class: "w-36",
                            MobileNavLinks {
                                links: &LINKS,
                                active_label: active_label(),
                                on_navigate: navigate,
                            }
                        }
                    }
                    NavLinks {
                        links: &LINKS,
                        active_label: active_label(),
                        on_navigate: navigate,
                        indicator: NavIndicator::Underline,
                        class: "max-md:hidden",
                    }
                }
                div { class: "flex items-center gap-4",
                    div { class: "flex items-center gap-2",
                        Badge { variant: BadgeVariant::Success, class: "gap-1.5",
                            span {
                                "aria-hidden": "true",
                                class: "bg-success size-1.5 rounded-full",
                            }
                            "Online"
                        }
                        Badge {
                            variant: BadgeVariant::Outline,
                            class: "gap-1.5 tabular-nums max-sm:hidden",
                            ZapIcon { class: "opacity-60" }
                            span { class: "sr-only", "Uptime" }
                            "99.9%"
                        }
                        Badge {
                            variant: BadgeVariant::Outline,
                            class: "gap-1.5 tabular-nums max-sm:hidden",
                            ClockIcon { class: "opacity-60" }
                            span { class: "sr-only", "Response time" }
                            "45ms"
                        }
                    }
                    SwitchRootPrimitive {
                        default_checked: true,
                        aria_label: "Server power",
                        class: POWER_TRACK,
                        SwitchThumbPrimitive { class: POWER_THUMB,
                            PowerOffIcon { class: off_class }
                            PowerIcon { class: on_class }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
