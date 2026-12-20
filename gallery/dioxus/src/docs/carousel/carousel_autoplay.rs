//! The slideshow of ndekoui's Carousel page, as
//! `app/docs/carousel/carousel-autoplay.tsx` draws it: it advances on its
//! own, with a toggle, a travelling dot and the time left.

use dioxus::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselAutoplayToggle, CarouselContent, CarouselIndicator, CarouselIndicatorVariant,
    CarouselItem, CarouselProgress, CarouselProgressType,
};

struct Slide {
    title: &'static str,
    src: &'static str,
    alt: &'static str,
}

const SLIDES: [Slide; 4] = [
    Slide {
        title: "Day 1, the harbour",
        src: "/images/scenes/scene-01.svg",
        alt: "A bright sun over the bay",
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

#[component]
pub fn CarouselAutoplay() -> Element {
    rsx! {
        div { class: "relative w-full max-w-md px-4 py-8",
            Carousel { autoplay: true, r#loop: true, aria_label: "Trip highlights",
                CarouselContent {
                    for slide in &SLIDES {
                        CarouselItem { key: "{slide.title}", class: "p-1",
                            figure { class: "relative overflow-hidden rounded-xl",
                                img {
                                    src: slide.src,
                                    alt: slide.alt,
                                    draggable: "false",
                                    class: "aspect-[3/2] w-full object-cover",
                                }
                                figcaption { class: "bg-card/90 text-foreground absolute bottom-3 left-3 rounded-lg px-2.5 py-1 text-xs font-medium",
                                    "{slide.title}"
                                }
                            }
                        }
                    }
                }
                div { class: "mt-2 flex items-center gap-3 p-1",
                    CarouselAutoplayToggle {}
                    CarouselIndicator {
                        variant: CarouselIndicatorVariant::Travel,
                        class: "static w-auto",
                    }
                    CarouselProgress { r#type: CarouselProgressType::Autoplay, class: "ml-auto w-20" }
                }
            }
        }
    }
}
