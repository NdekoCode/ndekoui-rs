use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselAutoplayToggle, CarouselContent, CarouselIndicator, CarouselIndicatorVariant,
    CarouselItem,
};

#[derive(Clone)]
struct Slide {
    title: &'static str,
    src: &'static str,
    alt: &'static str,
}

const SLIDES: [Slide; 4] = [
    Slide {
        title: "Day 1, the harbour",
        src: "/images/scenes/scene-01.svg",
        alt: "The bay in daylight",
    },
    Slide {
        title: "Day 2, meadow road",
        src: "/images/scenes/scene-02.svg",
        alt: "Green hills in spring light",
    },
    Slide {
        title: "Day 3, north ridge",
        src: "/images/scenes/scene-03.svg",
        alt: "The north ridge at midday",
    },
    Slide {
        title: "Day 4, the dunes",
        src: "/images/scenes/scene-06.svg",
        alt: "Warm dunes at the end of the day",
    },
];

pub struct CarouselAutoplay {
    key: Key,
}

component!(CarouselAutoplay);
ndekoui_gpui::default_new!(CarouselAutoplay);

#[allow(dead_code)]
impl CarouselAutoplay {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselAutoplay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .max_w(rems(28.0))
                    .px_4()
                    .py_8(),
            )
            .child(
                Carousel::new()
                    .autoplay(true)
                    .r#loop(true)
                    .aria_label("Trip highlights")
                    .child(CarouselContent::new().children(SLIDES.iter().map(|slide| {
                        CarouselItem::new()
                            .key(slide.title)
                            .look(Look::new().p_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .overflow_hidden()
                                            .rounded(theme().radius_xl),
                                    )
                                    .child(
                                        img(slide.src)
                                            .look(
                                                Look::new()
                                                    .aspect_ratio(3.0 / 2.0)
                                                    .w_full()
                                                    .object_fit(ObjectFit::Cover),
                                            )
                                            .aria_label(slide.alt),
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
                                            .child(slide.title),
                                    ),
                            )
                    })))
                    .child(
                        div()
                            .look(Look::new().mt_2().flex().items_center().gap_3().p_1())
                            .child(CarouselAutoplayToggle::new())
                            .child(
                                CarouselIndicator::new()
                                    .look(Look::new().relative().w_auto())
                                    .variant(CarouselIndicatorVariant::Travel),
                            ),
                    ),
            )
    }
}
