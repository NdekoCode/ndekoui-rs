//! The product tour of ndekoui's Sticky Scroll page, as
//! `app/docs/sticky-scroll/sticky-scroll-tour.tsx` draws it: four steps next
//! to a panel that shows the picture of the one being read.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::sticky_scroll::{StickyScroll, StickyScrollStep};

struct Step {
    title: &'static str,
    description: &'static str,
    image: &'static str,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Plan the route at home",
        description: "Draw the walk on the map, see the climbs ahead of time and the places to refill water on the way.",
        image: "/images/scenes/scene-01.svg",
    },
    Step {
        title: "Keep the map offline",
        description: "The route and twenty kilometres around it stay on the phone, for the valleys where the signal drops.",
        image: "/images/scenes/scene-03.svg",
    },
    Step {
        title: "Walk without looking down",
        description: "A short vibration before every turn, so the phone can stay in a pocket for most of the day.",
        image: "/images/scenes/scene-06.svg",
    },
    Step {
        title: "Share the day",
        description: "Distance, time and the three photos you starred, in one card your friends can open without an account.",
        image: "/images/scenes/scene-07.svg",
    },
];

fn scene_frame(image: &'static str) -> Element {
    rsx! {
        div {
            class: "bg-foreground/[0.04] rounded-2xl p-1.5",
            img {
                src: image,
                alt: "",
                width: "1200",
                height: "800",
                loading: "lazy",
                decoding: "async",
                class: "aspect-[3/2] w-full rounded-[calc(var(--radius-2xl)-0.375rem)] object-cover",
            }
        }
    }
}

fn drawn_step(step: Step) -> StickyScrollStep {
    StickyScrollStep {
        title: rsx! { {step.title} },
        description: rsx! { {step.description} },
        media: scene_frame(step.image),
    }
}

#[component]
pub fn StickyScrollTour() -> Element {
    let container_ref = use_scroll_container();
    let steps = STEPS.map(drawn_step);

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[480px] w-full overflow-y-auto rounded-xl px-6 sm:px-10",
            div {
                class: "flex h-[160px] flex-col justify-end gap-1 pb-4",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "A day out with Fernpath"
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    "Four steps, one picture each"
                }
            }
            StickyScroll {
                steps: steps.to_vec(),
                container_ref,
                frame_class: "h-[480px]",
                step_class: "min-h-[320px]",
            }
            div {
                class: "h-[200px]",
            }
        }
    }
}
