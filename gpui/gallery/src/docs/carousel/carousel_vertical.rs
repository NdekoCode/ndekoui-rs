use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselIndicator, CarouselIndicatorVariant, CarouselItem,
    CarouselNavigation,
};

#[derive(Clone)]
struct Room {
    name: &'static str,
    src: &'static str,
}

const ROOMS: [Room; 4] = [
    Room {
        name: "The loft",
        src: "/images/scenes/scene-02.svg",
    },
    Room {
        name: "Garden room",
        src: "/images/scenes/scene-05.svg",
    },
    Room {
        name: "The tower",
        src: "/images/scenes/scene-07.svg",
    },
    Room {
        name: "Lake suite",
        src: "/images/scenes/scene-08.svg",
    },
];

pub struct CarouselVertical {
    key: Key,
}

component!(CarouselVertical);
ndekoui_gpui::default_new!(CarouselVertical);

#[allow(dead_code)]
impl CarouselVertical {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselVertical {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().w_full().max_w_96().px_4().py_8())
            .child(
                Carousel::new()
                    .orientation(Orientation::Vertical)
                    .r#loop(true)
                    .aria_label("Rooms")
                    .child(CarouselContent::new().look(Look::new().h_72()).children(
                        ROOMS.iter().map(|room| {
                            CarouselItem::new()
                                .key(room.name)
                                .look(Look::new().flex_basis(relative(1.0)).p_1())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .relative()
                                                .h_full()
                                                .overflow_hidden()
                                                .rounded(theme().radius_xl),
                                        )
                                        .child(
                                            img(room.src)
                                                .look(
                                                    Look::new()
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover),
                                                )
                                                .aria_label(""),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().card.opacity(0.9))
                                                        .text_color(theme().foreground)
                                                        .absolute()
                                                        .bottom_3()
                                                        .left_3()
                                                        .rounded(theme().radius_lg)
                                                        .px_2p5()
                                                        .py_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(room.name),
                                        ),
                                )
                        }),
                    ))
                    .child(CarouselNavigation::new().always_show(true))
                    .child(
                        CarouselIndicator::new()
                            .look(Look::new().pr_4())
                            .variant(CarouselIndicatorVariant::Travel)
                            .look_button(Look::new().bg(theme().card.opacity(0.7))),
                    ),
            )
    }
}
