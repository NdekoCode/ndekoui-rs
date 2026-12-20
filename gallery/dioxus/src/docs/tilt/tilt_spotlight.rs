//! The poster of ndekoui's Tilt page, as `app/docs/tilt/tilt-spotlight.tsx`
//! draws it: a light follows the pointer over the leaning card.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::SpringOptions;

use crate::components::core::spotlight::Spotlight;
use crate::components::core::tilt::Tilt;

const LIGHT_SPRING: SpringOptions = SpringOptions::physical(26.7, 4.1, 0.2);

#[component]
pub fn TiltSpotlight() -> Element {
    rsx! {
        div { class: "aspect-video max-w-sm",
            Tilt {
                rotation_factor: 6.0,
                is_revese: true,
                style: "transform-origin:center center",
                spring_options: LIGHT_SPRING,
                class: "group relative rounded-lg",
                Spotlight {
                    class: "z-10 from-white/50 via-white/20 to-white/10 blur-2xl",
                    size: 248.0,
                    spring_options: LIGHT_SPRING,
                }
                div {
                    role: "img",
                    "aria-label": "Poster of Low Orbit: a planet, its ring and a small moon, in flat shapes.",
                    class: "bg-primary/10 relative h-32 w-full overflow-hidden rounded-lg grayscale duration-700 group-hover:grayscale-0",
                    div {
                        class: "bg-primary/50 absolute top-6 left-1/2 size-20 -translate-x-1/2 rounded-full",
                    }
                    div {
                        class: "bg-primary/30 absolute top-[3.75rem] left-1/2 h-2 w-44 -translate-x-1/2 rounded-full",
                    }
                    div { class: "bg-primary/40 absolute top-5 right-16 size-4 rounded-full" }
                }
            }
            div { class: "flex flex-col space-y-0.5 pt-3 pb-0",
                h3 { class: "text-muted-foreground text-sm font-medium", "Low Orbit" }
                p { class: "text-foreground text-sm", "Directed by Léa Moreau" }
            }
        }
    }
}
