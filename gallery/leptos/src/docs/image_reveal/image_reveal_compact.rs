//! Cabins in small rows, each with its image, as
//! `app/docs/image-reveal/image-reveal-compact.tsx` draws them.

use leptos::prelude::*;

use crate::components::core::image_reveal::{ImageReveal, ImageRevealItem};

struct Cabin {
    id: &'static str,
    title: &'static str,
    meta: &'static str,
    src: &'static str,
    href: &'static str,
}

const CABINS: [Cabin; 4] = [
    Cabin {
        id: "pine",
        title: "Pine cabin",
        meta: "2 guests",
        src: "/images/scenes/scene-04.svg",
        href: "#pine-cabin",
    },
    Cabin {
        id: "lake",
        title: "Lake house",
        meta: "6 guests",
        src: "/images/scenes/scene-08.svg",
        href: "#lake-house",
    },
    Cabin {
        id: "dune",
        title: "Dune shelter",
        meta: "1 guest",
        src: "/images/scenes/scene-06.svg",
        href: "#dune-shelter",
    },
    Cabin {
        id: "orchard",
        title: "Orchard barn",
        meta: "4 guests",
        src: "/images/scenes/scene-05.svg",
        href: "#orchard-barn",
    },
];

fn item_of(cabin: &Cabin) -> ImageRevealItem {
    ImageRevealItem {
        id: cabin.id.to_string(),
        title: cabin.title.to_string(),
        meta: Some(cabin.meta.to_string()),
        src: cabin.src.to_string(),
        href: Some(cabin.href.to_string()),
    }
}

fn items() -> Vec<ImageRevealItem> {
    CABINS.iter().map(item_of).collect()
}

#[component]
pub fn ImageRevealCompact() -> impl IntoView {
    view! {
        <div class="w-full max-w-md px-4 py-8">
            <ImageReveal
                items=items()
                row_class="py-2"
                title_class="text-base font-medium sm:text-base"
                image_class="aspect-[3/4] w-40"
            />
        </div>
    }
}
