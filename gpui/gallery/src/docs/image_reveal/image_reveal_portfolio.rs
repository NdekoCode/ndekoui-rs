use ndekoui_gpui::prelude::*;

use crate::components::core::image_reveal::{ImageReveal, ImageRevealItem};

#[derive(Clone)]
struct Project {
    id: &'static str,
    title: &'static str,
    meta: &'static str,
    src: &'static str,
    href: &'static str,
}

const PROJECTS: [Project; 4] = [
    Project {
        id: "harbour-light",
        title: "Harbour Light",
        meta: "2026",
        src: "/images/scenes/scene-01.svg",
        href: "#harbour-light",
    },
    Project {
        id: "meadow-school",
        title: "Meadow School",
        meta: "2025",
        src: "/images/scenes/scene-02.svg",
        href: "#meadow-school",
    },
    Project {
        id: "ridge-hut",
        title: "The Ridge Hut",
        meta: "2025",
        src: "/images/scenes/scene-03.svg",
        href: "#ridge-hut",
    },
    Project {
        id: "night-market",
        title: "Night Market",
        meta: "2024",
        src: "/images/scenes/scene-07.svg",
        href: "#night-market",
    },
];

fn item_of(project: &Project) -> ImageRevealItem {
    ImageRevealItem {
        id: project.id.to_string(),
        title: project.title.to_string(),
        meta: Some(project.meta.to_string()),
        src: project.src.to_string(),
        href: Some(project.href.to_string()),
    }
}

fn items() -> Vec<ImageRevealItem> {
    PROJECTS.iter().map(item_of).collect()
}

pub struct ImageRevealPortfolio {
    key: Key,
}

component!(ImageRevealPortfolio);
ndekoui_gpui::default_new!(ImageRevealPortfolio);

#[allow(dead_code)]
impl ImageRevealPortfolio {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageRevealPortfolio {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(42.0)).px_4().py_8())
            .child(ImageReveal::new().items(items()))
    }
}
