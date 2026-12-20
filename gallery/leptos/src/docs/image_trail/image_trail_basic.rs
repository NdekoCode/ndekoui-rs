//! A trail of eight scenes over the cover of a journal,
//! as `app/docs/image-trail/image-trail-basic.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::image_trail::{ImageTrail, ImageTrailImage};

const SCENES: [&str; 8] = [
    "/images/scenes/scene-01.svg",
    "/images/scenes/scene-02.svg",
    "/images/scenes/scene-03.svg",
    "/images/scenes/scene-04.svg",
    "/images/scenes/scene-05.svg",
    "/images/scenes/scene-06.svg",
    "/images/scenes/scene-07.svg",
    "/images/scenes/scene-08.svg",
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
pub fn ImageTrailBasic() -> impl IntoView {
    view! {
        <div class="w-full px-4 py-8">
            <ImageTrail
                images=images()
                class="bg-foreground/[0.025] grid h-80 place-items-center rounded-2xl"
            >
                <div class="flex flex-col items-center gap-1 px-6 text-center">
                    <p class="text-foreground text-2xl font-semibold text-balance sm:text-3xl">
                        "Eight stops, one coastline"
                    </p>
                    <p class="text-muted-foreground text-sm">"A field journal from the autumn trip"</p>
                </div>
            </ImageTrail>
        </div>
    }
}
