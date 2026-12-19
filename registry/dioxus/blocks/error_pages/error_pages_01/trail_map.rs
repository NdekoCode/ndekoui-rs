use dioxus::prelude::*;
use ndekoui_dioxus::motion::{EASE_IN_OUT, Transition};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

struct Spot {
    x: i32,
    y: i32,
}

const LEFT_PANEL: &str = "24,34 88,22 88,126 24,138";
const MIDDLE_PANEL: &str = "88,22 152,34 152,138 88,126";
const RIGHT_PANEL: &str = "152,34 216,22 216,126 152,138";

const CONTOURS: [&str; 5] = [
    "M28 62C44 54 62 60 86 48",
    "M28 84C46 78 60 86 86 74",
    "M92 104C110 96 128 108 150 100",
    "M156 110C174 100 190 106 214 94",
    "M156 82C176 74 194 80 214 70",
];

const WALKED: &str = "M44 112C56 98 66 100 74 88S82 72 86 68";

const LOST: &str = "M86 68C100 60 112 76 126 70S146 52 160 56S186 66 194 50";

const BREAK_POINT: Spot = Spot { x: 86, y: 68 };

const END_POINT: Spot = Spot { x: 194, y: 50 };

const PIN: &str = "M0 0C-2-4-6-7-6-11A6 6 0 1 1 6-11C6-7 2-4 0 0Z";

/// The trail's dashes at `pathLength: 1`, as motion writes them.
const FOUND_DASHES: &str = "1 1";

/// The trail's dashes at `pathLength: 0`.
const LOST_DASHES: &str = "0 1";

const DRAW: Transition = Transition::tween(0.7, EASE_OUT_STRONG);

/// `LET_GO`: the trail fades, then its length drops once it is gone.
const LET_GO_FADE: Transition = Transition::tween(0.15, EASE_IN_OUT);

const LET_GO_DELAY_MS: u64 = 150;

/// `FADE`, motion's tween of `{ duration: 0.2 }`.
const FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const PIN_ARRIVE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const PIN_ARRIVE_DELAY_MS: u64 = 500;

const PIN_LEAVE: Transition = Transition::tween(0.12, EASE_IN_OUT);

/// The pin grows from its tip, where it touches the map.
const PIN_ORIGIN: &str = "transform-origin:50% 100% 0;transform-box:fill-box";

fn dashes_of(is_found: bool) -> &'static str {
    if is_found {
        return FOUND_DASHES;
    }
    LOST_DASHES
}

fn opacity_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity:1";
    }
    "opacity:0"
}

/// `trailMotionOf`: under reduced motion the trail is whole at once and only fades in.
fn trail_transition_of(is_found: bool, should_reduce_motion: bool) -> String {
    if !is_found {
        let fade = LET_GO_FADE.css_timing().transition("opacity");
        return format!("{fade}, stroke-dasharray 0ms linear {LET_GO_DELAY_MS}ms");
    }
    if should_reduce_motion {
        return FADE.css_timing().transition("opacity");
    }
    let timing = DRAW.css_timing();
    let fade = timing.transition("opacity");
    let draw = timing.transition("stroke-dasharray");
    format!("{fade}, {draw}")
}

/// The trail's look, then, once the page is live, the transition that moves it there.
fn trail_style_of(is_found: bool, should_reduce_motion: bool, is_live: bool) -> String {
    let look = opacity_of(is_found);
    if !is_live {
        return look.to_string();
    }
    let dashes = dashes_of(is_found);
    let transition = trail_transition_of(is_found, should_reduce_motion);
    format!("{look};stroke-dasharray:{dashes};transition:{transition}")
}

fn break_style_of(is_found: bool, is_live: bool) -> String {
    let look = opacity_of(!is_found);
    if !is_live {
        return look.to_string();
    }
    let fade = FADE.css_timing().transition("opacity");
    format!("{look};transition:{fade}")
}

fn pin_look_of(is_found: bool, should_reduce_motion: bool) -> &'static str {
    if is_found {
        return "transform:none;opacity:1";
    }
    if should_reduce_motion {
        return "transform:none;opacity:0";
    }
    "transform:scale(0.8);opacity:0"
}

fn pin_transition_of(is_found: bool, should_reduce_motion: bool) -> String {
    if should_reduce_motion {
        let timing = FADE.css_timing();
        let grow = timing.transition("transform");
        let fade = timing.transition("opacity");
        return format!("{grow}, {fade}");
    }
    if is_found {
        let timing = PIN_ARRIVE.css_timing();
        let grow = timing.transition("transform");
        let fade = timing.transition("opacity");
        return format!("{grow} {PIN_ARRIVE_DELAY_MS}ms, {fade} {PIN_ARRIVE_DELAY_MS}ms");
    }
    let timing = PIN_LEAVE.css_timing();
    let grow = timing.transition("transform");
    let fade = timing.transition("opacity");
    format!("{grow}, {fade}")
}

fn pin_style_of(is_found: bool, should_reduce_motion: bool, is_live: bool) -> String {
    let look = pin_look_of(is_found, should_reduce_motion);
    if !is_live {
        return format!("{look};{PIN_ORIGIN}");
    }
    let transition = pin_transition_of(is_found, should_reduce_motion);
    format!("{look};{PIN_ORIGIN};transition:{transition}")
}

/// A folded map whose trail stops at the fold: it draws itself on to a pin once a page is found.
#[component]
pub fn TrailMap(is_found: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_live = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || is_live.set(true));
    let end_transform = format!("translate({} {})", END_POINT.x, END_POINT.y);
    let dashes = dashes_of(is_found);
    let trail_style = trail_style_of(is_found, should_reduce_motion(), is_live());
    let break_style = break_style_of(is_found, is_live());
    let pin_style = pin_style_of(is_found, should_reduce_motion(), is_live());
    rsx! {
        svg {
            "viewBox": "0 0 240 152",
            "aria-hidden": "true",
            class: "w-full max-w-[17rem] overflow-visible",
            ellipse {
                "cx": "120",
                "cy": "144",
                "rx": "96",
                "ry": "5",
                class: "fill-foreground/[0.05]",
            }
            polygon {
                "points": LEFT_PANEL,
                "stroke-width": "1",
                "vector-effect": "non-scaling-stroke",
                class: "fill-card stroke-border",
            }
            polygon {
                "points": MIDDLE_PANEL,
                "stroke-width": "1",
                "vector-effect": "non-scaling-stroke",
                class: "fill-card stroke-border",
            }
            polygon { "points": MIDDLE_PANEL, class: "fill-foreground/[0.045]" }
            polygon {
                "points": RIGHT_PANEL,
                "stroke-width": "1",
                "vector-effect": "non-scaling-stroke",
                class: "fill-card stroke-border",
            }
            for contour in CONTOURS {
                path {
                    key: "{contour}",
                    "d": contour,
                    "fill": "none",
                    "stroke-width": "1",
                    "vector-effect": "non-scaling-stroke",
                    class: "stroke-foreground/10",
                }
            }
            path {
                "d": LOST,
                "fill": "none",
                "stroke-width": "1.5",
                "stroke-dasharray": "2 5",
                "stroke-linecap": "round",
                class: "stroke-foreground/20",
            }
            path {
                "d": WALKED,
                "fill": "none",
                "stroke-width": "2.5",
                "stroke-linecap": "round",
                class: "stroke-primary",
            }
            path {
                "d": LOST,
                "fill": "none",
                "stroke-width": "2.5",
                "stroke-linecap": "round",
                class: "stroke-primary",
                "pathLength": "1",
                "stroke-dashoffset": "0",
                "stroke-dasharray": dashes,
                style: trail_style,
            }
            circle {
                "cx": "{BREAK_POINT.x}",
                "cy": "{BREAK_POINT.y}",
                "r": "3.5",
                "stroke-width": "1.5",
                class: "fill-background stroke-foreground/40",
                style: break_style,
            }
            circle {
                "cx": "44",
                "cy": "112",
                "r": "5",
                class: "fill-primary",
            }
            circle {
                "cx": "44",
                "cy": "112",
                "r": "2",
                class: "fill-primary-foreground",
            }
            g { "transform": end_transform,
                g { style: pin_style,
                    path { "d": PIN, class: "fill-primary" }
                    circle {
                        "cx": "0",
                        "cy": "-11",
                        "r": "2.2",
                        class: "fill-primary-foreground",
                    }
                }
            }
        }
    }
}
