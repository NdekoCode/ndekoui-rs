//! The rooms of a house, one above the other, as
//! `app/docs/image-accordion/image-accordion-vertical.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use crate::components::core::image_accordion::{ImageAccordion, ImageAccordionItem};

struct Room {
    id: &'static str,
    src: &'static str,
    alt: &'static str,
    title: &'static str,
    description: &'static str,
}

const ROOMS: [Room; 3] = [
    Room {
        id: "loft",
        src: "/images/scenes/scene-02.svg",
        alt: "Hills seen from the loft window",
        title: "The loft",
        description: "Two beds, a view on the hills",
    },
    Room {
        id: "garden",
        src: "/images/scenes/scene-05.svg",
        alt: "Hills behind the garden room",
        title: "Garden room",
        description: "Ground floor, opens on the orchard",
    },
    Room {
        id: "tower",
        src: "/images/scenes/scene-07.svg",
        alt: "The night sky from the tower",
        title: "The tower",
        description: "One bed, the best stars",
    },
];

fn item_of(room: &Room) -> ImageAccordionItem {
    ImageAccordionItem {
        id: room.id.to_string(),
        src: room.src.to_string(),
        alt: room.alt.to_string(),
        title: room.title.to_string(),
        description: Some(room.description.to_string()),
        href: None,
    }
}

fn items() -> Vec<ImageAccordionItem> {
    ROOMS.iter().map(item_of).collect()
}

#[component]
pub fn ImageAccordionVertical() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm px-4 py-8">
            <ImageAccordion
                items=items()
                orientation=Orientation::Vertical
                class="h-96"
            />
        </div>
    }
}
