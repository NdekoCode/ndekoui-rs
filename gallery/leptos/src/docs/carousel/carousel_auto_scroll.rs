//! The scenes that scroll on their own of ndekoui's Carousel page, as
//! `app/docs/carousel/carousel-auto-scroll.tsx` draws them.

use leptos::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;

struct Scene {
    title: &'static str,
    src: &'static str,
}

const SCENES: [Scene; 6] = [
    Scene {
        title: "Harbour",
        src: "/images/scenes/scene-01.svg",
    },
    Scene {
        title: "Meadow",
        src: "/images/scenes/scene-02.svg",
    },
    Scene {
        title: "Ridge",
        src: "/images/scenes/scene-03.svg",
    },
    Scene {
        title: "Valley",
        src: "/images/scenes/scene-04.svg",
    },
    Scene {
        title: "Dunes",
        src: "/images/scenes/scene-06.svg",
    },
    Scene {
        title: "Shore",
        src: "/images/scenes/scene-08.svg",
    },
];

fn figure_of(scene: &'static Scene) -> impl IntoView {
    view! {
        <figure class="flex w-40 flex-col gap-1.5">
            <img
                src=scene.src
                alt=scene.title
                draggable="false"
                class="aspect-[4/3] w-full rounded-xl object-cover"
            />
            <figcaption class="text-muted-foreground text-xs">{scene.title}</figcaption>
        </figure>
    }
}

#[component]
pub fn CarouselAutoScroll() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl px-4 py-8">
            <InfiniteSlider speed=40.0 speed_on_hover=10.0 gap=12.0>
                {SCENES.iter().map(figure_of).collect_view()}
            </InfiniteSlider>
        </div>
    }
}
