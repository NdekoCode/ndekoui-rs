//! The market day of ndekoui's Sticky Scroll page, as
//! `app/docs/sticky-scroll/sticky-scroll-sections.tsx` draws it: three
//! sections, each one covered by the next.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::sticky_scroll::{StickySection, StickySections};

struct Moment {
    time: &'static str,
    title: &'static str,
    text: &'static str,
}

const MOMENTS: [Moment; 3] = [
    Moment {
        time: "06:30",
        title: "Set up",
        text: "Traders unload on the closed street. Each pitch is chalked on the ground with its number, and the covered stalls go up first.",
    },
    Moment {
        time: "09:00",
        title: "Doors open",
        text: "The welcome desk hands out coffee and the printed map. Most questions are about the bakery, which sells out before eleven.",
    },
    Moment {
        time: "14:00",
        title: "Pack up",
        text: "Stalls come down in reverse order. By three the street is swept and the tables are back in the hall for next Saturday.",
    },
];

fn surface_of(index: usize) -> &'static str {
    let is_even = index.is_multiple_of(2);
    if is_even {
        return "bg-card";
    }
    "bg-muted"
}

fn corners_of(index: usize) -> &'static str {
    if index == 0 {
        return "";
    }
    "rounded-t-2xl"
}

fn moment_section((index, moment): (usize, Moment)) -> Element {
    let section_class = cn(&[
        "h-[400px] justify-center gap-3 px-8 sm:px-12",
        surface_of(index),
        corners_of(index),
    ]);

    rsx! {
        StickySection {
            key: "{moment.time}",
            "aria-label": moment.title,
            class: section_class,
            span {
                class: "text-muted-foreground text-[13px] tabular-nums",
                {moment.time}
            }
            h3 {
                class: "text-foreground text-2xl font-semibold text-balance",
                {moment.title}
            }
            p {
                class: "text-muted-foreground max-w-md text-sm",
                {moment.text}
            }
        }
    }
}

#[component]
pub fn StickyScrollSections() -> Element {
    let container_ref = use_scroll_container();
    let moments = MOMENTS.into_iter().enumerate();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[400px] w-full overflow-y-auto rounded-xl",
            StickySections {
                {moments.map(moment_section)}
            }
            div {
                class: "text-muted-foreground flex h-[200px] items-center justify-center text-[13px]",
                "See you next Saturday"
            }
        }
    }
}
