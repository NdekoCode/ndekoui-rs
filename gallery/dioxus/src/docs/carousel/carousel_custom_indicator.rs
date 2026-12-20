//! The setup steps of ndekoui's Carousel page, as
//! `app/docs/carousel/carousel-custom-indicator.tsx` draws them: numbered
//! buttons outside the carousel hold its position.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::carousel::{Carousel, CarouselContent, CarouselItem};

struct Step {
    title: &'static str,
    meta: &'static str,
    tile: &'static str,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Connect your calendar",
        meta: "Two minutes",
        tile: "bg-primary/10",
    },
    Step {
        title: "Invite your team",
        meta: "Up to 10 members on the free plan",
        tile: "bg-success/10",
    },
    Step {
        title: "Create a first board",
        meta: "Start from a template",
        tile: "bg-warning/10",
    },
    Step {
        title: "Share the weekly view",
        meta: "Read only for guests",
        tile: "bg-info/10",
    },
];

const STEP_BUTTON: &str = "bg-foreground/[0.03] text-muted-foreground size-12 rounded-lg text-[13px] font-medium tabular-nums transition-colors";

fn step_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.08] text-foreground";
    }
    ""
}

fn item_of((step_index, step): (usize, &Step)) -> Element {
    let tile_class = cn(&[
        "flex aspect-square flex-col justify-end rounded-xl p-4",
        step.tile,
    ]);
    let number = step_index + 1;
    let count = STEPS.len();

    rsx! {
        CarouselItem { key: "{step.title}", class: "p-4",
            div { class: tile_class,
                span { class: "text-muted-foreground text-xs tabular-nums",
                    "Step {number} of {count}"
                }
                span { class: "text-foreground text-sm font-medium", "{step.title}" }
                span { class: "text-muted-foreground text-xs", "{step.meta}" }
            }
        }
    }
}

#[component]
pub fn CarouselCustomIndicator() -> Element {
    let mut index = use_signal(|| 0_usize);
    let button_of = |step_index: usize| {
        let is_active = step_index == index();
        let button_class = cn(&[STEP_BUTTON, step_tone_of(is_active)]);
        let number = step_index + 1;
        rsx! {
            button {
                key: "{step_index}",
                r#type: "button",
                aria_label: "Go to step {number}",
                aria_current: "{is_active}",
                onclick: move |_| index.set(step_index),
                class: button_class,
                "{number}"
            }
        }
    };
    let buttons = (0..STEPS.len()).map(button_of);

    rsx! {
        div { class: "relative w-full max-w-xs py-8",
            Carousel { index: index(), on_index_change: move |next| index.set(next),
                CarouselContent { class: "relative", {STEPS.iter().enumerate().map(item_of)} }
            }
            div { class: "flex w-full justify-center space-x-3 px-4", {buttons} }
        }
    }
}
