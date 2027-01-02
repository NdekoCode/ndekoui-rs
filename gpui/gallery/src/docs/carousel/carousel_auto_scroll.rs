use ndekoui_gpui::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;

#[derive(Clone)]
struct Scene {
    title: &'static str,
    src: &'static str,
}

const SCENES: [Scene; 6] = [
    Scene {
        title: "Harbour",
        src: "/images/scenes/scene-01.svg",
    },
    Scene {
        title: "Meadow",
        src: "/images/scenes/scene-02.svg",
    },
    Scene {
        title: "Ridge",
        src: "/images/scenes/scene-03.svg",
    },
    Scene {
        title: "Valley",
        src: "/images/scenes/scene-04.svg",
    },
    Scene {
        title: "Dunes",
        src: "/images/scenes/scene-06.svg",
    },
    Scene {
        title: "Shore",
        src: "/images/scenes/scene-08.svg",
    },
];

pub struct CarouselAutoScroll {
    key: Key,
}

component!(CarouselAutoScroll);
ndekoui_gpui::default_new!(CarouselAutoScroll);

#[allow(dead_code)]
impl CarouselAutoScroll {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselAutoScroll {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(42.0)).px_4().py_8())
            .child(
                InfiniteSlider::new()
                    .speed(40.0)
                    .speed_on_hover(10.0)
                    .gap(12.0)
                    .children(SCENES.iter().map(|scene| {
                        div()
                            .id(scene.title)
                            .look(Look::new().flex().w_40().flex_col().gap_1p5())
                            .child(
                                img(scene.src)
                                    .look(
                                        Look::new()
                                            .aspect_ratio(4.0 / 3.0)
                                            .w_full()
                                            .rounded(theme().radius_xl)
                                            .object_fit(ObjectFit::Cover),
                                    )
                                    .aria_label(scene.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(scene.title),
                            )
                    })),
            )
    }
}
