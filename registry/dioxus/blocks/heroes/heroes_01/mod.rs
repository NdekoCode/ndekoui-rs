pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, ChevronRightIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;

/// The title on the left, a short paragraph and two actions on the right, under
/// an announcement link.
#[component]
pub fn Heroes01() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto grid max-w-6xl gap-8 md:grid-cols-2 md:items-end md:gap-12",
                div { class: "flex flex-col items-start gap-5",
                    a {
                        href: HERO.announcement.href,
                        class: "bg-card hairline-ring ring-border hover:bg-foreground/[0.03] focus-visible:ring-ring/25 dark:bg-foreground/[0.04] inline-flex max-w-full items-center gap-2 rounded-full py-1 ps-1 pe-3 text-xs font-medium shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]",
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground rounded-full",
                            "{HERO.announcement.label}"
                        }
                        span { class: "truncate", "{HERO.announcement.text}" }
                        ChevronRightIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                    }
                    h1 { class: "text-4xl font-semibold text-balance sm:text-5xl",
                        "{HERO.title}"
                    }
                }
                div { class: "flex flex-col gap-6 md:pb-1.5",
                    p { class: "text-muted-foreground max-w-md text-base text-pretty",
                        "{HERO.description}"
                    }
                    div { class: "flex flex-wrap gap-2",
                        Button { size: ButtonSize::Lg, href: "#",
                            "{HERO.primary_action}"
                            ArrowRightIcon {
                            }
                        }
                        Button {
                            size: ButtonSize::Lg,
                            variant: ButtonVariant::Outline,
                            href: "#",
                            "{HERO.secondary_action}"
                        }
                    }
                    p { class: "text-muted-foreground text-xs", "{HERO.note}" }
                }
            }
        }
    }
}
