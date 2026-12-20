//! The photo gallery of ndekoui's Carousel page, as
//! `app/docs/carousel/carousel-thumbnails.tsx` draws it: a strip of
//! thumbnails under the slides.

use dioxus::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselThumbnail, CarouselThumbnails,
};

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

#[component]
pub fn CarouselThumbnailsExample() -> Element {
    rsx! {
        div { class: "relative w-full max-w-md px-4 py-8",
            Carousel { aria_label: "Photo gallery",
                CarouselContent {
                    for photo in &PHOTOS {
                        CarouselItem { key: "{photo.title}", class: "p-1",
                            img {
                                src: photo.src,
                                alt: photo.title,
                                draggable: "false",
                                class: "aspect-[3/2] w-full rounded-xl object-cover",
                            }
                        }
                    }
                }
                CarouselThumbnails { class: "mt-2",
                    for (index , photo) in PHOTOS.iter().enumerate() {
                        CarouselThumbnail { key: "{photo.title}", index, aria_label: photo.title,
                            img {
                                src: photo.src,
                                alt: "",
                                draggable: "false",
                                class: "size-full object-cover",
                            }
                        }
                    }
                }
            }
        }
    }
}
