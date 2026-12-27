use dioxus::prelude::*;

use crate::components::ui::audio_player::MediaPlayer;

use super::drawing::{
    HOLES, awl_of, board_of, has_hole, page_turn_of, pages_of, progress_of, thread_of,
};
use super::model::SceneKind;

const TABLE: &str = "background:color-mix(in oklab,var(--series-2) 28%,black)";

#[component]
fn Fold(progress: f64) -> Element {
    rsx! {
        rect { x: "70", y: "40", width: "90", height: "100", class: "fill-white" }
        for line in 0..5 {
            rect { key: "{line}", x: "80", y: "{58 + line * 14}", width: "64", height: "2", class: "fill-black/15" }
        }
        g { style: page_turn_of(progress),
            rect { x: "160", y: "40", width: "90", height: "100", class: "fill-neutral-200" }
        }
        line { x1: "160", y1: "40", x2: "160", y2: "140", "stroke-width": "1", class: "stroke-black/30" }
    }
}

#[component]
fn Pierce(progress: f64) -> Element {
    let holes = 0..HOLES.len();
    let pierced = holes.filter(|index| has_hole(progress, *index));
    rsx! {
        path { d: "M60 118 160 104 260 118 260 132 160 118 60 132Z", class: "fill-white" }
        path { d: "M60 132 160 118 260 132", "stroke-width": "1", class: "fill-none stroke-black/30" }
        for index in pierced {
            circle { key: "{index}", cx: "{HOLES[index]}", cy: "116", r: "3", class: "fill-black" }
        }
        g { style: awl_of(progress),
            rect { x: "-6", y: "18", width: "12", height: "34", rx: "5", fill: "var(--series-3)" }
            path { d: "M-2 52 2 52 0 82Z", class: "fill-neutral-300" }
        }
    }
}

#[component]
fn Stitch(progress: f64) -> Element {
    rsx! {
        rect { x: "60", y: "50", width: "200", height: "80", rx: "2", class: "fill-white" }
        for hole in HOLES {
            circle { key: "{hole}", cx: "{hole}", cy: "90", r: "3.5", class: "fill-black" }
        }
        path {
            d: "M160 90C140 70 120 70 100 90 130 116 190 116 220 90 200 70 180 70 160 90L172 60 148 62 160 90",
            "pathLength": "1",
            "stroke-width": "3",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            stroke: "var(--series-1)",
            class: "fill-none",
            style: thread_of(progress),
        }
    }
}

#[component]
fn Press(progress: f64) -> Element {
    rsx! {
        rect { x: "70", y: "150", width: "180", height: "10", rx: "2", fill: "var(--series-3)" }
        g { style: pages_of(progress),
            for page in 0..8 {
                rect { key: "{page}", x: "90", y: "{94 + page * 7}", width: "140", height: "6", class: "fill-white" }
            }
        }
        g { style: board_of(progress),
            rect { x: "70", y: "38", width: "180", height: "10", rx: "2", fill: "var(--series-3)" }
            rect { x: "130", y: "12", width: "60", height: "26", rx: "4", class: "fill-neutral-400" }
        }
    }
}

#[component]
pub fn Scene(player: MediaPlayer, kind: SceneKind) -> Element {
    let progress = progress_of(player.position(), player.duration());
    rsx! {
        svg {
            "viewBox": "0 0 320 180",
            "aria-hidden": "true",
            class: "size-full",
            style: TABLE,
            match kind {
                SceneKind::Fold => rsx! {
                    Fold { progress }
                },
                SceneKind::Pierce => rsx! {
                    Pierce { progress }
                },
                SceneKind::Stitch => rsx! {
                    Stitch { progress }
                },
                SceneKind::Press => rsx! {
                    Press { progress }
                },
            }
        }
    }
}
