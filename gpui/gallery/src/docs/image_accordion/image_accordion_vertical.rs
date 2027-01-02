use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::core::image_accordion::{ImageAccordion, ImageAccordionItem};

#[derive(Clone)]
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

pub struct ImageAccordionVertical {
    key: Key,
}

component!(ImageAccordionVertical);
ndekoui_gpui::default_new!(ImageAccordionVertical);

#[allow(dead_code)]
impl ImageAccordionVertical {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageAccordionVertical {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w_96().px_4().py_8())
            .child(
                ImageAccordion::new()
                    .look(Look::new().h_96())
                    .items(items())
                    .orientation(Orientation::Vertical),
            )
    }
}
