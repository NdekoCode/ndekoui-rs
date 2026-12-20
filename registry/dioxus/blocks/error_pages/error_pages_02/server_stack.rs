use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop};

use super::session::LoadStatus;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlateTone {
    Ok,
    Error,
    Running,
}

const PLATE_TOPS: [i32; 3] = [14, 50, 86];

const MIDDLE_PLATE: usize = 1;

const FIRST_LIGHT_X: i32 = 46;

const LIGHT_XS: [i32; 3] = [FIRST_LIGHT_X, 56, 66];

const OTHER_LIGHT_XS: [i32; 2] = [56, 66];

const VENT_XS: [i32; 3] = [140, 146, 152];

const FILL_MOTION: &str = "transition-[fill] duration-300";

/// A running light before its first blink, as its `initial`.
const LIGHT_FIRST_STYLE: &str = "opacity:0.25";

const BLINK_SECONDS: f64 = 0.9;

const BLINK_STAGGER_SECONDS: f64 = 0.15;

const fn first_light_fill_of(tone: PlateTone) -> &'static str {
    match tone {
        PlateTone::Ok => "fill-success",
        PlateTone::Error => "fill-destructive",
        PlateTone::Running => "fill-info",
    }
}

const fn plate_tint_of(tone: PlateTone) -> &'static str {
    match tone {
        PlateTone::Ok => "fill-transparent",
        PlateTone::Error => "fill-destructive/[0.07]",
        PlateTone::Running => "fill-info/[0.06]",
    }
}

fn blink_of(index: usize) -> KeyframeLoop {
    let values = [LoopValue::Opacity(vec![0.25, 1.0, 0.25])];
    let position = index as f64;
    let delay = position * BLINK_STAGGER_SECONDS;
    let timing = LoopTiming {
        duration: BLINK_SECONDS,
        ease: EASE_IN_OUT,
        delay,
    };
    KeyframeLoop::new(&values, timing)
}

fn middle_tone_of(status: LoadStatus) -> PlateTone {
    if status == LoadStatus::Retrying {
        return PlateTone::Running;
    }
    if status == LoadStatus::Recovered {
        return PlateTone::Ok;
    }
    PlateTone::Error
}

fn tone_of(index: usize, status: LoadStatus) -> PlateTone {
    if index == MIDDLE_PLATE {
        return middle_tone_of(status);
    }
    PlateTone::Ok
}

/// A light that blinks while a retry is really on its way.
#[component]
fn RunningLight(x: i32, y: i32, index: usize) -> Element {
    let looped = use_keyframe_loop(&blink_of(index));
    rsx! {
        circle {
            "cx": "{x}",
            "cy": "{y}",
            "r": "3",
            class: "fill-info",
            style: LIGHT_FIRST_STYLE,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
        }
    }
}

#[component]
fn Plate(top: i32, tone: PlateTone) -> Element {
    let light_y = top + 14;
    let vent_top = top + 9;
    let vent_bottom = top + 19;
    let bar_y = light_y - 2;
    let is_running = tone == PlateTone::Running;
    let tint = plate_tint_of(tone);
    let tint_class = cn(&[FILL_MOTION, tint]);
    let first_fill = first_light_fill_of(tone);
    let first_class = cn(&[FILL_MOTION, first_fill]);
    rsx! {
        g {
            rect {
                "x": "30",
                "y": "{top}",
                width: "140",
                height: "28",
                "rx": "7",
                "stroke-width": "1",
                "vector-effect": "non-scaling-stroke",
                class: "fill-card stroke-border",
            }
            rect {
                "x": "30",
                "y": "{top}",
                width: "140",
                height: "28",
                "rx": "7",
                class: tint_class,
            }
            if is_running {
                for (index, x) in LIGHT_XS.into_iter().enumerate() {
                    RunningLight {
                        key: "{x}",
                        x,
                        y: light_y,
                        index,
                    }
                }
            } else {
                circle {
                    "cx": "{FIRST_LIGHT_X}",
                    "cy": "{light_y}",
                    "r": "3",
                    class: first_class,
                }
                for x in OTHER_LIGHT_XS {
                    circle {
                        key: "{x}",
                        "cx": "{x}",
                        "cy": "{light_y}",
                        "r": "3",
                        class: "fill-foreground/15",
                    }
                }
            }
            rect {
                "x": "82",
                "y": "{bar_y}",
                width: "40",
                height: "4",
                "rx": "2",
                class: "fill-foreground/10",
            }
            for x in VENT_XS {
                line {
                    key: "{x}",
                    "x1": "{x}",
                    "x2": "{x}",
                    "y1": "{vent_top}",
                    "y2": "{vent_bottom}",
                    "stroke-width": "1.5",
                    "stroke-linecap": "round",
                    class: "stroke-foreground/15",
                }
            }
        }
    }
}

/// Three servers, the middle one failing: its lights run while a retry is on its way and turn
/// green once the page is back.
#[component]
pub fn ServerStack(status: LoadStatus) -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 200 128",
            "aria-hidden": "true",
            class: "w-full max-w-[12rem] overflow-visible",
            ellipse {
                "cx": "100",
                "cy": "122",
                "rx": "76",
                "ry": "4",
                class: "fill-foreground/[0.05]",
            }
            for (index, top) in PLATE_TOPS.into_iter().enumerate() {
                Plate { key: "{top}", top, tone: tone_of(index, status) }
            }
        }
    }
}
