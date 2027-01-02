use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::CompassIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

pub struct HoverCardsTilt {
    key: Key,
}

component!(HoverCardsTilt);
ndekoui_gpui::default_new!(HoverCardsTilt);

#[allow(dead_code)]
impl HoverCardsTilt {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HoverCardsTilt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let image = HoverEffectCardImage {
            src: "/images/scenes/scene-07.svg".to_string(),
            alt: "A full moon over a dark ridge".to_string(),
        };
        let meta = Roots::new()
            .child(CompassIcon::new().look(Look::new().size_3p5()))
            .child(div().child("Starts at the north car park"))
            .into_any_element();

        HoverEffectCard::new()
            .look(Look::new().w_full().max_w_72())
            .effect(HoverEffect::Tilt)
            .href("#")
            .title("Night walk on the Calder ridge")
            .description("A guided route of 11 km with a stop at the old lookout")
            .image(image)
            .meta(meta)
    }
}
