use leptos::prelude::*;
use ndekoui_leptos::icons::ClockIcon;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

struct Article {
    title: &'static str,
    description: &'static str,
    reading_time: &'static str,
    image_src: &'static str,
    image_alt: &'static str,
}

const ARTICLES: [Article; 2] = [
    Article {
        title: "Planning a quarter without a roadmap deck",
        description: "How the Fernhill team keeps goals in one living page",
        reading_time: "6 min read",
        image_src: "/images/scenes/scene-02.svg",
        image_alt: "Green hills in daylight",
    },
    Article {
        title: "What we learned shipping weekly for a year",
        description: "Small releases, fewer surprises and a calmer on-call",
        reading_time: "9 min read",
        image_src: "/images/scenes/scene-06.svg",
        image_alt: "Low dunes at dusk",
    },
];

#[component]
pub fn HoverCardsZoom() -> impl IntoView {
    let cards = ARTICLES.map(|article| {
        let image = HoverEffectCardImage {
            src: article.image_src.to_string(),
            alt: article.image_alt.to_string(),
        };
        let meta = move || {
            view! {
                <ClockIcon class="size-3.5" />
                <span>{article.reading_time}</span>
            }
        };
        view! {
            <HoverEffectCard
                effect=HoverEffect::Zoom
                href="#"
                title=article.title
                description=article.description
                image=image
                meta=meta
            />
        }
    });

    view! { <div class="grid w-full max-w-xl gap-4 sm:grid-cols-2">{cards}</div> }
}
