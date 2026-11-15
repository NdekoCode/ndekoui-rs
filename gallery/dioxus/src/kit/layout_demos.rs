//! The demos of the layout group, as `app/kit/_demos/layout-demos.tsx`
//! draws them in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};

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
