use ndekoui_gpui::prelude::*;

use crate::components::core::image_trail::{ImageTrail, ImageTrailImage};

const SCENES: [&str; 6] = [
    "/images/scenes/scene-02.svg",
    "/images/scenes/scene-04.svg",
    "/images/scenes/scene-06.svg",
    "/images/scenes/scene-08.svg",
    "/images/scenes/scene-01.svg",
    "/images/scenes/scene-03.svg",
];

fn image_of(src: &&str) -> ImageTrailImage {
    ImageTrailImage {
        src: src.to_string(),
    }
}

fn images() -> Vec<ImageTrailImage> {
    SCENES.iter().map(image_of).collect()
}

pub struct ImageTrailStack {
    key: Key,
}

component!(ImageTrailStack);
ndekoui_gpui::default_new!(ImageTrailStack);

#[allow(dead_code)]
impl ImageTrailStack {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageTrailStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().w_full().px_4().py_8()).child(
            ImageTrail::new()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.025))
                        .h_80()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_2xl),
                )
                .images(images())
                .persist(true)
                .max_visible(6_usize)
                .distance(110.0)
                .image_look(
                    Look::new()
                        .h(rems(9.0))
                        .w(rems(13.0))
                        .rounded(theme().radius_xl),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .px_6()
                                .text_center(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_2xl()
                                        .line_height(rems(2.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance()
                                        .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                )
                                .child("The mood board for spring"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_sm()
                                        .line_height(rems(1.25)),
                                )
                                .child("The last six pictures stay where they landed"),
                        ),
                ),
        )
    }
}
