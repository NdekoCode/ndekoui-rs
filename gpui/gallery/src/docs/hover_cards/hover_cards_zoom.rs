use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

#[derive(Clone)]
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

pub struct HoverCardsZoom {
    key: Key,
}

component!(HoverCardsZoom);
ndekoui_gpui::default_new!(HoverCardsZoom);

#[allow(dead_code)]
impl HoverCardsZoom {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HoverCardsZoom {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(36.0))
                    .gap_4()
                    .sm(|look| look.grid_cols(2)),
            )
            .children(ARTICLES.into_iter().map(|article| {
                HoverEffectCard::new()
                    .key(article.title)
                    .effect(HoverEffect::Zoom)
                    .href("#")
                    .title(article.title)
                    .description(article.description)
                    .image(HoverEffectCardImage {
                        src: article.image_src.to_string(),
                        alt: article.image_alt.to_string(),
                    })
                    .meta(
                        Roots::new()
                            .child(ClockIcon::new().look(Look::new().size_3p5()))
                            .child(div().child(article.reading_time))
                            .into_any_element(),
                    )
            }))
    }
}
