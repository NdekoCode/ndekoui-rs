//! The demos of the layout group, as `app/kit/_demos/layout-demos.tsx`
//! draws them in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::components::ui::separator::Separator;

const SETTINGS_SECTIONS: [&str; 3] = ["Members", "Billing", "Security"];

/// A project card with its status, a line about it and a way in.
#[component]
pub fn CardDemo() -> Element {
    rsx! {
        Card { class: "w-full max-w-sm",
            CardHeader {
                CardTitle { "Website redesign" }
                CardDescription { "Updated this morning by Lena" }
                CardAction {
                    Badge { variant: BadgeVariant::Info, "In review" }
                }
            }
            CardContent { class: "text-muted-foreground text-[13px]",
                "New pages for pricing, docs and the changelog."
            }
            CardFooter {
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Open project" }
            }
        }
    }
}

/// A workspace name above a line, then the settings sections, each apart.
#[component]
pub fn SeparatorDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3 text-[13px]",
            div { class: "flex flex-col gap-0.5",
                p { class: "font-medium", "Atlas Studio" }
                p { class: "text-muted-foreground text-xs", "Workspace on the Team plan" }
            }
            Separator {}
            div { class: "text-muted-foreground flex h-4 items-center gap-3",
                for (index, section) in SETTINGS_SECTIONS.iter().enumerate() {
                    div {
                        key: "{section}",
                        class: "flex h-full items-center gap-3",
                        if index > 0 {
                            Separator { orientation: Orientation::Vertical }
                        }
                        span { "{section}" }
                    }
                }
            }
        }
    }
}
