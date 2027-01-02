use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselThumbnail, CarouselThumbnails,
};

#[derive(Clone)]
struct Photo {
    title: &'static str,
    src: &'static str,
}

const PHOTOS: [Photo; 8] = [
    Photo {
        title: "Harbour at noon",
        src: "/images/scenes/scene-01.svg",
    },
    Photo {
        title: "Meadow road",
        src: "/images/scenes/scene-02.svg",
    },
    Photo {
        title: "North ridge",
        src: "/images/scenes/scene-03.svg",
    },
    Photo {
        title: "Low valley",
        src: "/images/scenes/scene-04.svg",
    },
    Photo {
        title: "Hills after rain",
        src: "/images/scenes/scene-05.svg",
    },
    Photo {
        title: "Dunes at dusk",
        src: "/images/scenes/scene-06.svg",
    },
    Photo {
        title: "Night camp",
        src: "/images/scenes/scene-07.svg",
    },
    Photo {
        title: "Morning shore",
        src: "/images/scenes/scene-08.svg",
    },
];

pub struct CarouselThumbnailsExample {
    key: Key,
}

component!(CarouselThumbnailsExample);
ndekoui_gpui::default_new!(CarouselThumbnailsExample);

#[allow(dead_code)]
impl CarouselThumbnailsExample {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselThumbnailsExample {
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
                    .aria_label("Photo gallery")
                    .child(CarouselContent::new().children(PHOTOS.iter().map(|photo| {
                        CarouselItem::new()
                            .key(photo.title)
                            .look(Look::new().p_1())
                            .child(
                                img(photo.src)
                                    .look(
                                        Look::new()
                                            .aspect_ratio(3.0 / 2.0)
                                            .w_full()
                                            .rounded(theme().radius_xl)
                                            .object_fit(ObjectFit::Cover),
                                    )
                                    .aria_label(photo.title),
                            )
                    })))
                    .child(CarouselThumbnails::new().look(Look::new().mt_2()).children(
                        PHOTOS.iter().enumerate().map(|(index, photo)| {
                            CarouselThumbnail::new()
                                .key(photo.title)
                                .index(index)
                                .aria_label(photo.title)
                                .child(
                                    img(photo.src)
                                        .look(Look::new().size_full().object_fit(ObjectFit::Cover))
                                        .aria_label(""),
                                )
                        }),
                    )),
            )
    }
}
