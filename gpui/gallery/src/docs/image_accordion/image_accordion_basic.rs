use ndekoui_gpui::prelude::*;

use crate::components::core::image_accordion::{ImageAccordion, ImageAccordionItem};

#[derive(Clone)]
struct Stop {
    id: &'static str,
    src: &'static str,
    alt: &'static str,
    title: &'static str,
    description: &'static str,
}

const STOPS: [Stop; 5] = [
    Stop {
        id: "harbour",
        src: "/images/scenes/scene-01.svg",
        alt: "The bay in daylight",
        title: "The harbour",
        description: "Day 1, ferry at 08:30",
    },
    Stop {
        id: "meadow",
        src: "/images/scenes/scene-02.svg",
        alt: "Green hills in spring light",
        title: "Meadow road",
        description: "Day 2, 14 km on foot",
    },
    Stop {
        id: "ridge",
        src: "/images/scenes/scene-03.svg",
        alt: "The north ridge at midday",
        title: "North ridge",
        description: "Day 3, the long climb",
    },
    Stop {
        id: "dunes",
        src: "/images/scenes/scene-06.svg",
        alt: "Warm dunes at the end of the day",
        title: "The dunes",
        description: "Day 4, sunset at 18:45",
    },
    Stop {
        id: "night",
        src: "/images/scenes/scene-07.svg",
        alt: "The valley under a full moon",
        title: "Night camp",
        description: "Day 5, the last evening",
    },
];

fn item_of(stop: &Stop) -> ImageAccordionItem {
    ImageAccordionItem {
        id: stop.id.to_string(),
        src: stop.src.to_string(),
        alt: stop.alt.to_string(),
        title: stop.title.to_string(),
        description: Some(stop.description.to_string()),
        href: None,
    }
}

fn items() -> Vec<ImageAccordionItem> {
    STOPS.iter().map(item_of).collect()
}

pub struct ImageAccordionBasic {
    key: Key,
}

component!(ImageAccordionBasic);
ndekoui_gpui::default_new!(ImageAccordionBasic);

#[allow(dead_code)]
impl ImageAccordionBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageAccordionBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_8())
            .child(ImageAccordion::new().items(items()).default_value("ridge"))
    }
}
