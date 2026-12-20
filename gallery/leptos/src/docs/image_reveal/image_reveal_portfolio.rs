//! The projects of a portfolio, each with its image, as
//! `app/docs/image-reveal/image-reveal-portfolio.tsx` draws them.

use leptos::prelude::*;

use crate::components::core::image_reveal::{ImageReveal, ImageRevealItem};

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

#[component]
pub fn ImageRevealPortfolio() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl px-4 py-8">
            <ImageReveal
                items=items()
            />
        </div>
    }
}
