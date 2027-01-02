use ndekoui_gpui::prelude::*;

use crate::components::core::image_reveal::{ImageReveal, ImageRevealItem};

#[derive(Clone)]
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

pub struct ImageRevealCompact {
    key: Key,
}

component!(ImageRevealCompact);
ndekoui_gpui::default_new!(ImageRevealCompact);

#[allow(dead_code)]
impl ImageRevealCompact {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageRevealCompact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(28.0)).px_4().py_8())
            .child(
                ImageReveal::new()
                    .items(items())
                    .row_look(Look::new().py_2())
                    .title_look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::MEDIUM)
                            .sm(|look| look.text_base().line_height(rems(1.5))),
                    )
                    .image_look(Look::new().aspect_ratio(3.0 / 4.0).w_40()),
            )
    }
}
