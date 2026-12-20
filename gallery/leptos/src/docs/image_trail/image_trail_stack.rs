//! A trail whose last six pictures stay where they landed,
//! as `app/docs/image-trail/image-trail-stack.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::image_trail::{ImageTrail, ImageTrailImage};

const SCENES: [&str; 6] = [
    "/images/scenes/scene-02.svg",
    "/images/scenes/scene-04.svg",
    "/images/scenes/scene-06.svg",
    "/images/scenes/scene-08.svg",
    "/images/scenes/scene-01.svg",
    "/images/scenes/scene-03.svg",
];

fn image_of(src: &&str) -> ImageTrailImage {
    ImageTrailImage {
        src: src.to_string(),
    }
}

fn images() -> Vec<ImageTrailImage> {
    SCENES.iter().map(image_of).collect()
}

#[component]
pub fn ImageTrailStack() -> impl IntoView {
    view! {
        <div class="w-full px-4 py-8">
            <ImageTrail
                images=images()
                persist=true
                max_visible=6_usize
                distance=110.0
                image_class="h-36 w-52 rounded-xl"
                class="bg-foreground/[0.025] grid h-80 place-items-center rounded-2xl"
            >
                <div class="flex flex-col items-center gap-1 px-6 text-center">
                    <p class="text-foreground text-2xl font-semibold text-balance sm:text-3xl">
                        "The mood board for spring"
                    </p>
                    <p class="text-muted-foreground text-sm">"The last six pictures stay where they landed"</p>
                </div>
            </ImageTrail>
        </div>
    }
}
