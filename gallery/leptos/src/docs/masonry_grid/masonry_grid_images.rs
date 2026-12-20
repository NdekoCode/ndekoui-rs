//! Photos of every shape packed in three columns, as
//! `app/docs/masonry-grid/masonry-grid-images.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::masonry_grid::{MasonryGrid, MasonryGridItem};

struct Photo {
    id: &'static str,
    title: &'static str,
    src: &'static str,
    shape: &'static str,
}

const PHOTOS: [Photo; 9] = [
    Photo {
        id: "harbour",
        title: "Harbour at noon",
        src: "/images/scenes/scene-01.svg",
        shape: "aspect-[3/4]",
    },
    Photo {
        id: "meadow",
        title: "Meadow road",
        src: "/images/scenes/scene-02.svg",
        shape: "aspect-[3/2]",
    },
    Photo {
        id: "ridge",
        title: "North ridge",
        src: "/images/scenes/scene-03.svg",
        shape: "aspect-square",
    },
    Photo {
        id: "valley",
        title: "Low valley",
        src: "/images/scenes/scene-04.svg",
        shape: "aspect-[4/5]",
    },
    Photo {
        id: "hills",
        title: "Hills after rain",
        src: "/images/scenes/scene-05.svg",
        shape: "aspect-[3/2]",
    },
    Photo {
        id: "dunes",
        title: "Dunes at dusk",
        src: "/images/scenes/scene-06.svg",
        shape: "aspect-[2/3]",
    },
    Photo {
        id: "night",
        title: "Night camp",
        src: "/images/scenes/scene-07.svg",
        shape: "aspect-square",
    },
    Photo {
        id: "shore",
        title: "Morning shore",
        src: "/images/scenes/scene-08.svg",
        shape: "aspect-[3/4]",
    },
    Photo {
        id: "bay",
        title: "The bay again",
        src: "/images/scenes/scene-01.svg",
        shape: "aspect-[3/2]",
    },
];

const PHOTO_CLASS: &str = "bg-foreground/[0.04] w-full rounded-xl object-cover";

fn figure_of(photo: &'static Photo) -> impl IntoView {
    let image_class = cn(&[PHOTO_CLASS, photo.shape]);

    view! {
        <figure class="flex flex-col gap-2">
            <img
                src=photo.src
                alt=photo.title
                loading="lazy"
                decoding="async"
                class=image_class
            />
            <figcaption class="text-muted-foreground text-xs">{photo.title}</figcaption>
        </figure>
    }
}

fn item_of(photo: &'static Photo) -> MasonryGridItem {
    MasonryGridItem::new(photo.id, move || figure_of(photo))
}

fn items() -> Vec<MasonryGridItem> {
    PHOTOS.iter().map(item_of).collect()
}

#[component]
pub fn MasonryGridImages() -> impl IntoView {
    view! {
        <div class="w-full max-w-3xl px-4 py-8">
            <MasonryGrid
                items=items()
                column_width=180.0
                max_columns=3_usize
                reveal_on_view=true
            />
        </div>
    }
}
