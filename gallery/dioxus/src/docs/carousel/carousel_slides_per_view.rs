//! The cabins of ndekoui's Carousel page, two and a half in view, as
//! `app/docs/carousel/carousel-slides-per-view.tsx` draws them.

use dioxus::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNavigation, CarouselProgress,
};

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

#[component]
pub fn CarouselSlidesPerView() -> Element {
    rsx! {
        div { class: "relative w-full max-w-lg px-4 py-8",
            Carousel { slides_per_view: 2.5, aria_label: "Cabins",
                CarouselContent { class: "-ml-3",
                    for cabin in &CABINS {
                        CarouselItem { key: "{cabin.name}", class: "pl-3",
                            div { class: "flex flex-col gap-2",
                                img {
                                    src: cabin.src,
                                    alt: "",
                                    draggable: "false",
                                    class: "aspect-[4/5] w-full rounded-xl object-cover",
                                }
                                span { class: "flex flex-col",
                                    span { class: "text-foreground text-[13px] font-medium",
                                        "{cabin.name}"
                                    }
                                    span { class: "text-muted-foreground text-xs tabular-nums",
                                        {guests_label(cabin.guests)}
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "mt-4 flex items-center gap-4 p-1",
                    CarouselProgress {}
                    CarouselNavigation {
                        class: "static w-auto translate-y-0 gap-2 px-0",
                        always_show: true,
                    }
                }
            }
        }
    }
}
