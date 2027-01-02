use ndekoui_gpui::prelude::*;

use crate::components::core::image_accordion::{ImageAccordion, ImageAccordionItem};

#[derive(Clone)]
struct Story {
    id: &'static str,
    src: &'static str,
    alt: &'static str,
    title: &'static str,
    description: &'static str,
    href: &'static str,
}

const STORIES: [Story; 3] = [
    Story {
        id: "coast",
        src: "/images/scenes/scene-08.svg",
        alt: "A quiet shore in the morning",
        title: "Walking the coast in four days",
        description: "A route with a ferry at both ends",
        href: "#walking-the-coast",
    },
    Story {
        id: "valley",
        src: "/images/scenes/scene-04.svg",
        alt: "A valley with the sun low over the ridges",
        title: "Where the valley ends",
        description: "Three cabins, no road",
        href: "#where-the-valley-ends",
    },
    Story {
        id: "hills",
        src: "/images/scenes/scene-05.svg",
        alt: "Layered hills in soft evening colours",
        title: "Hills after the rain",
        description: "Short loops for wet weeks",
        href: "#hills-after-the-rain",
    },
];

fn item_of(story: &Story) -> ImageAccordionItem {
    ImageAccordionItem {
        id: story.id.to_string(),
        src: story.src.to_string(),
        alt: story.alt.to_string(),
        title: story.title.to_string(),
        description: Some(story.description.to_string()),
        href: Some(story.href.to_string()),
    }
}

fn items() -> Vec<ImageAccordionItem> {
    STORIES.iter().map(item_of).collect()
}

pub struct ImageAccordionLinks {
    key: Key,
}

component!(ImageAccordionLinks);
ndekoui_gpui::default_new!(ImageAccordionLinks);

#[allow(dead_code)]
impl ImageAccordionLinks {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageAccordionLinks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_8())
            .child(
                ImageAccordion::new()
                    .look(Look::new().sm(|look| look.h_72()))
                    .items(items()),
            )
    }
}
