//! The night ferry of ndekoui's Scroll Animation page, as
//! `app/docs/scroll-animation/scroll-animation-parallax.tsx` draws it: a
//! picture that slides in its frame between the paragraphs of an article.

use leptos::html::Div;
use leptos::prelude::*;

use crate::components::core::scroll_animation::ScrollParallax;

const BEFORE: [&str; 2] = [
    "The ferry to Larkspur Sound leaves the harbour at nine. In summer the deck is full of walkers who finished the coast path that afternoon and want to see it again from the water.",
    "The crossing takes forty minutes. The cliffs pass on the left, then the old signal house, then the long beach where the path began in the morning.",
];

const AFTER: [&str; 2] = [
    "By the time the boat reaches the sound, the light is almost gone. The lamps of the village come on one by one along the quay.",
    "The last bus back to town waits for the ferry. Nobody has ever seen it leave without the walkers on board.",
];

fn paragraph_of(text: &'static str) -> impl IntoView {
    view! { <p class="text-muted-foreground text-sm">{text}</p> }
}

#[component]
pub fn ScrollAnimationParallax() -> impl IntoView {
    let container_ref = NodeRef::<Div>::new();

    view! {
        <div
            node_ref=container_ref
            class="relative h-[440px] w-full overflow-y-auto rounded-xl px-6 py-16 sm:px-10"
        >
            <article class="mx-auto flex max-w-md flex-col gap-4">
                <h3 class="text-foreground text-xl font-semibold text-balance">
                    "The night ferry"
                </h3>
                {BEFORE.map(paragraph_of).collect_view()}
                <ScrollParallax
                    container_ref=container_ref
                    strength=32.0
                    class="my-4 aspect-[16/10] rounded-xl"
                >
                    <img
                        src="/images/scenes/scene-07.svg"
                        alt=""
                        width="1200"
                        height="800"
                        loading="lazy"
                        decoding="async"
                        class="size-full object-cover"
                    />
                </ScrollParallax>
                {AFTER.map(paragraph_of).collect_view()}
            </article>
        </div>
    }
}
