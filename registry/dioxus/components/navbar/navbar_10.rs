use dioxus::prelude::*;
use ndekoui_dioxus::icons::MicIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::logo::LogoLink;
use super::parts::search_field::SearchField;
use super::parts::theme_toggle::ThemeToggle;

/// A logo, a centred search with voice input, community and start links,
/// and a theme toggle.
#[component]
pub fn Navbar10() -> Element {
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-2 sm:gap-4",
                div { class: "flex-1",
                    LogoLink { class: "w-fit" }
                }
                div { class: "grow max-sm:hidden",
                    SearchField {
                        container_class: "mx-auto w-full max-w-xs",
                        end: rsx! {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                aria_label: "Search by voice",
                                class: "text-muted-foreground",
                                MicIcon {}
                            }
                        },
                    }
                }
                div { class: "flex flex-1 items-center justify-end gap-2",
                    Button { variant: ButtonVariant::Ghost, href: "#", "Community" }
                    Button { href: "#", "Get started" }
                    ThemeToggle {}
                }
            }
        }
    }
}
