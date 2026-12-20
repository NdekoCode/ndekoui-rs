//! The coast path of ndekoui's Horizontal Scroll page, as
//! `app/docs/horizontal-scroll/horizontal-scroll-scenes.tsx` draws it: eight
//! stops that slide by as the area scrolls down.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::horizontal_scroll::HorizontalScroll;

struct Stop {
    name: &'static str,
    distance: &'static str,
    note: &'static str,
    image: &'static str,
}

const STOPS: [Stop; 8] = [
    Stop {
        name: "Gull Point",
        distance: "0 km",
        note: "Start at the car park above the dunes",
        image: "/images/scenes/scene-01.svg",
    },
    Stop {
        name: "Saltmarsh Inlet",
        distance: "3.4 km",
        note: "A boardwalk over the reed beds",
        image: "/images/scenes/scene-02.svg",
    },
    Stop {
        name: "Heron Cliffs",
        distance: "6.1 km",
        note: "The steepest climb of the day",
        image: "/images/scenes/scene-03.svg",
    },
    Stop {
        name: "Old Signal House",
        distance: "8.8 km",
        note: "Water tap and a bench facing west",
        image: "/images/scenes/scene-04.svg",
    },
    Stop {
        name: "Fernbay",
        distance: "11.2 km",
        note: "Harbour café, open until four",
        image: "/images/scenes/scene-05.svg",
    },
    Stop {
        name: "Pine Ridge",
        distance: "14.0 km",
        note: "A shaded path through the pines",
        image: "/images/scenes/scene-06.svg",
    },
    Stop {
        name: "Night ferry",
        distance: "16.5 km",
        note: "The last crossing leaves at nine",
        image: "/images/scenes/scene-07.svg",
    },
    Stop {
        name: "Larkspur Sound",
        distance: "18.3 km",
        note: "End of the path, bus back to town",
        image: "/images/scenes/scene-08.svg",
    },
];

fn stop_card(stop: Stop) -> Element {
    rsx! {
        article {
            key: "{stop.name}",
            class: "bg-foreground/[0.04] w-[248px] shrink-0 rounded-xl p-1.5 sm:w-[288px]",
            img {
                src: stop.image,
                alt: "",
                width: "1200",
                height: "800",
                loading: "lazy",
                decoding: "async",
                class: "aspect-[3/2] w-full rounded-lg object-cover",
            }
            div {
                class: "flex items-baseline justify-between gap-3 px-1.5 pt-2.5",
                h3 {
                    class: "text-foreground text-sm font-medium",
                    {stop.name}
                }
                span {
                    class: "text-muted-foreground text-xs tabular-nums",
                    {stop.distance}
                }
            }
            p {
                class: "text-muted-foreground px-1.5 pt-0.5 pb-1.5 text-xs",
                {stop.note}
            }
        }
    }
}

#[component]
pub fn HorizontalScrollScenes() -> Element {
    let container_ref = use_scroll_container();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[480px] w-full overflow-y-auto rounded-xl",
            div {
                class: "flex h-[240px] flex-col items-center justify-center gap-1 px-6 text-center",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "Larkspur coast path"
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    "Eight stops over 18 km, scroll down to walk the route"
                }
            }
            HorizontalScroll {
                container_ref,
                frame_class: "h-[480px]",
                aria_label: "Stops on the Larkspur coast path",
                {STOPS.into_iter().map(stop_card)}
            }
            div {
                class: "text-muted-foreground flex h-[240px] items-center justify-center text-[13px]",
                "End of the route"
            }
        }
    }
}
