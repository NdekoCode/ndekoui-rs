//! The rooms of ndekoui's Carousel page, one above the other, as
//! `app/docs/carousel/carousel-vertical.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselIndicator, CarouselIndicatorVariant, CarouselItem,
    CarouselNavigation,
};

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

#[component]
pub fn CarouselVertical() -> Element {
    rsx! {
        div { class: "relative w-full max-w-sm px-4 py-8",
            Carousel { orientation: Orientation::Vertical, r#loop: true, aria_label: "Rooms",
                CarouselContent { class: "h-72",
                    for room in &ROOMS {
                        CarouselItem { key: "{room.name}", class: "basis-full p-1",
                            figure { class: "relative h-full overflow-hidden rounded-xl",
                                img {
                                    src: room.src,
                                    alt: "",
                                    draggable: "false",
                                    class: "size-full object-cover",
                                }
                                figcaption { class: "bg-card/90 text-foreground absolute bottom-3 left-3 rounded-lg px-2.5 py-1 text-xs font-medium",
                                    "{room.name}"
                                }
                            }
                        }
                    }
                }
                CarouselNavigation { always_show: true }
                CarouselIndicator {
                    variant: CarouselIndicatorVariant::Travel,
                    class: "pr-4",
                    class_button: "bg-card/70",
                }
            }
        }
    }
}
