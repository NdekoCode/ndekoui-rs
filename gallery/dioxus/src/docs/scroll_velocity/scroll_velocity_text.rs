//! The two rows of phrases of ndekoui's Scroll Velocity page, as
//! `app/docs/scroll-velocity/scroll-velocity-text.tsx` draws them: they run
//! opposite ways and lean with the speed.

use dioxus::prelude::*;

use crate::components::core::scroll_velocity::{
    ScrollVelocity, ScrollVelocityDirection, ScrollVelocityRow,
};

const FIRST_ROW: [&str; 3] = ["Plan the week", "Write it down", "Ship on Friday"];

const SECOND_ROW: [&str; 3] = ["Review in pairs", "Keep the notes", "Start again"];

fn phrase_item(phrase: &'static str) -> Element {
    rsx! {
        span {
            key: "{phrase}",
            class: "flex items-center gap-8 pr-8",
            span {
                {phrase}
            }
            span {
                "aria-hidden": "true",
                class: "bg-foreground/15 size-2 rounded-full",
            }
        }
    }
}

#[component]
pub fn ScrollVelocityText() -> Element {
    rsx! {
        ScrollVelocity {
            class: "w-full gap-2 py-10",
            ScrollVelocityRow {
                gap: 0.0,
                class: "text-foreground text-4xl font-semibold sm:text-6xl",
                {FIRST_ROW.into_iter().map(phrase_item)}
            }
            ScrollVelocityRow {
                gap: 0.0,
                direction: ScrollVelocityDirection::Right,
                class: "text-muted-foreground text-4xl font-semibold sm:text-6xl",
                {SECOND_ROW.into_iter().map(phrase_item)}
            }
        }
    }
}
