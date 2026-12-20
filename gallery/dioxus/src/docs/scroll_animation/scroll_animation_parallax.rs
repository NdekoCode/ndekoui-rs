//! The night ferry of ndekoui's Scroll Animation page, as
//! `app/docs/scroll-animation/scroll-animation-parallax.tsx` draws it: a
//! picture that slides in its frame between the paragraphs of an article.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::scroll_animation::ScrollParallax;

const BEFORE: [&str; 2] = [
    "The ferry to Larkspur Sound leaves the harbour at nine. In summer the deck is full of walkers who finished the coast path that afternoon and want to see it again from the water.",
    "The crossing takes forty minutes. The cliffs pass on the left, then the old signal house, then the long beach where the path began in the morning.",
];

const AFTER: [&str; 2] = [
    "By the time the boat reaches the sound, the light is almost gone. The lamps of the village come on one by one along the quay.",
    "The last bus back to town waits for the ferry. Nobody has ever seen it leave without the walkers on board.",
];

fn paragraph_of(text: &'static str) -> Element {
    rsx! {
        p {
            key: "{text}",
            class: "text-muted-foreground text-sm",
            {text}
        }
    }
}

#[component]
pub fn ScrollAnimationParallax() -> Element {
    let container_ref = use_scroll_container();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[440px] w-full overflow-y-auto rounded-xl px-6 py-16 sm:px-10",
            article {
                class: "mx-auto flex max-w-md flex-col gap-4",
                h3 {
                    class: "text-foreground text-xl font-semibold text-balance",
                    "The night ferry"
                }
                {BEFORE.into_iter().map(paragraph_of)}
                ScrollParallax {
                    container_ref,
                    strength: 32.0,
                    class: "my-4 aspect-[16/10] rounded-xl",
                    img {
                        src: "/images/scenes/scene-07.svg",
                        alt: "",
                        width: "1200",
                        height: "800",
                        loading: "lazy",
                        decoding: "async",
                        class: "size-full object-cover",
                    }
                }
                {AFTER.into_iter().map(paragraph_of)}
            }
        }
    }
}
