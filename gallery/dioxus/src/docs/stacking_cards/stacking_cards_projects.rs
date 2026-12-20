//! The selected work of ndekoui's Stacking Cards page, as
//! `app/docs/stacking-cards/stacking-cards-projects.tsx` draws it: four
//! projects of a studio, one card over the other.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::stacking_cards::{StackingCard, StackingCards};

struct Project {
    client: &'static str,
    title: &'static str,
    summary: &'static str,
    year: &'static str,
    image: &'static str,
}

const PROJECTS: [Project; 4] = [
    Project {
        client: "Tidewell ferries",
        title: "Timetables riders read at a glance",
        summary: "Every crossing of the day on one screen, with the next boat first and the last one marked before it is too late.",
        year: "2026",
        image: "/images/scenes/scene-05.svg",
    },
    Project {
        client: "Brightmoor library",
        title: "A catalogue search that forgives typos",
        summary: "Readers find the book they half remember. Loans went up in the first month, and the desk gets fewer calls.",
        year: "2025",
        image: "/images/scenes/scene-04.svg",
    },
    Project {
        client: "Ashgrove clinic",
        title: "Booking a visit in three taps",
        summary: "Patients pick a reason, a day and a doctor. The receptionist sees the morning fill up before the phones ring.",
        year: "2025",
        image: "/images/scenes/scene-02.svg",
    },
    Project {
        client: "Fernhill farm shop",
        title: "Weekly boxes ordered by Thursday",
        summary: "Customers swap what they do not want and the farm knows how much to pick on Friday morning.",
        year: "2024",
        image: "/images/scenes/scene-06.svg",
    },
];

fn project_card(project: Project) -> Element {
    rsx! {
        StackingCard {
            key: "{project.client}",
            class: "bg-card hairline-ring ring-border max-w-xl rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            article {
                class: "grid h-[320px] grid-rows-[1fr_auto] sm:h-[280px] sm:grid-cols-2 sm:grid-rows-1",
                img {
                    src: project.image,
                    alt: "",
                    width: "1200",
                    height: "800",
                    loading: "lazy",
                    decoding: "async",
                    class: "size-full min-h-0 object-cover",
                }
                div {
                    class: "flex flex-col justify-between gap-3 p-5",
                    div {
                        class: "flex flex-col gap-1.5",
                        span {
                            class: "text-muted-foreground text-xs",
                            {project.client}
                        }
                        h3 {
                            class: "text-foreground text-base font-semibold text-balance",
                            {project.title}
                        }
                        p {
                            class: "text-muted-foreground line-clamp-3 text-[13px] sm:line-clamp-none",
                            {project.summary}
                        }
                    }
                    span {
                        class: "text-muted-foreground text-xs tabular-nums",
                        {project.year}
                    }
                }
            }
        }
    }
}

#[component]
pub fn StackingCardsProjects() -> Element {
    let container_ref = use_scroll_container();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[460px] w-full overflow-y-auto rounded-xl px-4 sm:px-8",
            div {
                class: "flex h-[140px] flex-col justify-end gap-1 pb-2 text-center",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "Selected work"
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    "Four projects from the Quillstone studio"
                }
            }
            StackingCards {
                container_ref,
                frame_class: "h-[460px]",
                {PROJECTS.into_iter().map(project_card)}
            }
            div {
                class: "text-muted-foreground flex h-[200px] items-center justify-center text-[13px]",
                "More work on request"
            }
        }
    }
}
