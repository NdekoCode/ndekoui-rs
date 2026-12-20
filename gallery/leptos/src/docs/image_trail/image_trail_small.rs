//! A short trail of small tiles,
//! as `app/docs/image-trail/image-trail-small.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::image_trail::{ImageTrail, ImageTrailImage};

const SCENES: [&str; 4] = [
    "/images/scenes/scene-03.svg",
    "/images/scenes/scene-05.svg",
    "/images/scenes/scene-07.svg",
    "/images/scenes/scene-01.svg",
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
pub fn ImageTrailSmall() -> impl IntoView {
    view! {
        <div class="w-full px-4 py-8">
            <ImageTrail
                images=images()
                max_visible=10_usize
                distance=36.0
                lifetime=500_u64
                image_class="size-16 rounded-lg"
                class="bg-foreground/[0.025] grid h-72 place-items-center rounded-2xl"
            >
                <p class="text-foreground text-lg font-medium">"Short trail, small tiles"</p>
            </ImageTrail>
        </div>
    }
}
