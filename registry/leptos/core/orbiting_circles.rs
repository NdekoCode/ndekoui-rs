use std::f64::consts::PI;

use leptos::prelude::*;
use ndekoui_leptos::{cn, js_cos, js_sin};

const FULL_TURN: f64 = 360.0;

const HALF_TURN: f64 = 180.0;

const MIN_SPEED: f64 = 0.01;

/// The smallest length JavaScript writes without an exponent.
const MIN_PLAIN: f64 = 1e-6;

const RING_CLASS: &str = "pointer-events-none absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 animate-spin rounded-full motion-reduce:animate-none";

const PATH_CLASS: &str = "hairline-ring ring-border";

const ITEM_CLASS: &str = "pointer-events-auto absolute flex -translate-x-1/2 -translate-y-1/2 animate-spin items-center justify-center motion-reduce:animate-none";

/// The directions of the ring and of its items, which turn the other way
/// to stay upright.
struct Directions {
    ring: &'static str,
    item: &'static str,
}

fn directions_of(reverse: bool) -> Directions {
    if reverse {
        return Directions {
            ring: "reverse",
            item: "normal",
        };
    }
    Directions {
        ring: "normal",
        item: "reverse",
    }
}

fn play_state_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "paused";
    }
    "running"
}

/// The style that turns an element: a turn in `seconds`, one way.
fn turn_style_of(seconds: f64, direction: &str, is_paused: bool) -> String {
    let play_state = play_state_of(is_paused);
    format!(
        "animation-duration:{seconds}s;animation-direction:{direction};animation-play-state:{play_state}"
    )
}

/// A length as JavaScript prints it: a tiny one takes an exponent.
fn number_text_of(value: f64) -> String {
    let size = value.abs();
    let is_tiny = size < MIN_PLAIN && size > 0.0;
    if is_tiny {
        return format!("{value:e}");
    }
    value.to_string()
}

fn slot_place_of(index: usize, count: usize, start_angle: f64, radius: f64) -> String {
    let step = FULL_TURN / count as f64;
    let degrees = start_angle + step * index as f64;
    let angle = degrees * PI / HALF_TURN;
    let x = number_text_of(js_cos(angle) * radius);
    let y = number_text_of(js_sin(angle) * radius);
    format!("left:calc(50% + {x}px);top:calc(50% + {y}px)")
}

fn path_class_of(path: bool) -> &'static str {
    if path {
        return PATH_CLASS;
    }
    ""
}

/// Items that turn round the centre of the box around them, which must be
/// positioned, each staying upright. Under reduced motion they stay still.
#[component]
pub fn OrbitingCircles(
    /// What turns, evenly spread round the circle.
    items: Vec<AnyView>,
    /// The radius of the circle, in pixels.
    #[prop(default = 120.0)]
    radius: f64,
    /// One turn, in seconds.
    #[prop(default = 24.0)]
    duration: f64,
    /// How many times faster than `duration` the items turn.
    #[prop(default = 1.0)]
    speed: f64,
    /// Turns the items the other way.
    #[prop(optional)]
    reverse: bool,
    /// Where the first item starts, in degrees from the right.
    #[prop(default = -90.0)]
    start_angle: f64,
    /// The side of the box each item takes, in pixels.
    #[prop(default = 40.0)]
    icon_size: f64,
    /// Whether the circle itself shows.
    #[prop(default = true)]
    path: bool,
    /// Holds the items where they are.
    #[prop(into, optional)]
    paused: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let directions = directions_of(reverse);
    let diameter = radius * 2.0;
    let seconds = duration / speed.max(MIN_SPEED);
    let count = items.len();
    let ring_style = move || {
        let turn = turn_style_of(seconds, directions.ring, paused.get());
        format!("width:{diameter}px;height:{diameter}px;{turn}")
    };
    let ring_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[RING_CLASS, path_class_of(path), &caller_class])
    };
    let mut slots = Vec::with_capacity(count);
    for (index, item) in items.into_iter().enumerate() {
        let place = slot_place_of(index, count, start_angle, radius);
        let slot_style = move || {
            let turn = turn_style_of(seconds, directions.item, paused.get());
            format!("{place};width:{icon_size}px;height:{icon_size}px;{turn}")
        };
        slots.push(view! {
            <div style=slot_style class=ITEM_CLASS>
                {item}
            </div>
        });
    }

    view! {
        <div style=ring_style class=ring_class>
            {slots}
        </div>
    }
}
