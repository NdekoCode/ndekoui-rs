use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::HERO;

/// The opening screen: the promise, and the two ways in.
#[component]
pub fn Hero() -> Element {
    let mut is_shown = use_signal(|| false);

    rsx! {
        section {
            id: "hero",
            class: "flex min-h-[calc(100svh-5.5rem)] items-center px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div {
                class: "mx-auto w-full max-w-3xl",
                onvisible: move |event| {
                    let is_on_screen = event.is_intersecting().unwrap_or_default();
                    if is_on_screen {
                        is_shown.set(true);
                    }
                },
                Settle {
                    is_shown: is_shown(),
                    class: "flex flex-col items-center gap-6 text-center",
                    SettleItem {
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground h-6 px-2",
                            "{HERO.eyebrow}"
                        }
                    }
                    SettleItem {
                        h1 { class: "text-4xl font-semibold text-balance sm:text-5xl lg:text-6xl",
                            "{HERO.title}"
                        }
                    }
                    SettleItem {
                        p { class: "text-muted-foreground mx-auto max-w-xl text-base text-pretty",
                            "{HERO.description}"
                        }
                    }
                    SettleItem { class: "flex flex-wrap justify-center gap-2 pt-1",
                        Button { size: ButtonSize::Lg, href: HERO.primary_href,
                            "{HERO.primary_action}"
                            ArrowRightIcon {}
                        }
                        Button {
                            size: ButtonSize::Lg,
                            variant: ButtonVariant::Outline,
                            href: HERO.secondary_href,
                            "{HERO.secondary_action}"
                        }
                    }
                }
            }
        }
    }
}
