use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNavigation, CarouselProgress,
};

#[derive(Clone)]
struct Cabin {
    name: &'static str,
    guests: u32,
    src: &'static str,
}

const CABINS: [Cabin; 6] = [
    Cabin {
        name: "Pine cabin",
        guests: 2,
        src: "/images/scenes/scene-04.svg",
    },
    Cabin {
        name: "Lake house",
        guests: 6,
        src: "/images/scenes/scene-08.svg",
    },
    Cabin {
        name: "Dune shelter",
        guests: 1,
        src: "/images/scenes/scene-06.svg",
    },
    Cabin {
        name: "Orchard barn",
        guests: 4,
        src: "/images/scenes/scene-05.svg",
    },
    Cabin {
        name: "Ridge hut",
        guests: 3,
        src: "/images/scenes/scene-03.svg",
    },
    Cabin {
        name: "Harbour loft",
        guests: 2,
        src: "/images/scenes/scene-01.svg",
    },
];

fn guests_label(count: u32) -> String {
    if count == 1 {
        return "1 guest".to_string();
    }
    format!("{count} guests")
}

pub struct CarouselSlidesPerView {
    key: Key,
}

component!(CarouselSlidesPerView);
ndekoui_gpui::default_new!(CarouselSlidesPerView);

#[allow(dead_code)]
impl CarouselSlidesPerView {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselSlidesPerView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .max_w(rems(32.0))
                    .px_4()
                    .py_8(),
            )
            .child(
                Carousel::new()
                    .slides_per_view(2.5)
                    .aria_label("Cabins")
                    .child(
                        CarouselContent::new()
                            .look(Look::new().ml_neg_3())
                            .children(CABINS.iter().map(|cabin| {
                                CarouselItem::new()
                                    .key(cabin.name)
                                    .look(Look::new().pl_3())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_2())
                                            .child(
                                                img(cabin.src)
                                                    .look(
                                                        Look::new()
                                                            .aspect_ratio(4.0 / 5.0)
                                                            .w_full()
                                                            .rounded(theme().radius_xl)
                                                            .object_fit(ObjectFit::Cover),
                                                    )
                                                    .aria_label(""),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().foreground)
                                                                    .text_size(px(13.0))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(cabin.name),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(guests_label(cabin.guests)),
                                                    ),
                                            ),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_4().flex().items_center().gap_4().p_1())
                            .child(CarouselProgress::new())
                            .child(
                                CarouselNavigation::new()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .left_auto()
                                            .top_auto()
                                            .w_auto()
                                            .translate_y(px(0.0))
                                            .gap_2()
                                            .px_0(),
                                    )
                                    .always_show(true),
                            ),
                    ),
            )
    }
}
