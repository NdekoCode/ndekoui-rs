use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::demo_band::DemoBand;
use self::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use self::parts::loops::{loops_js, use_scene};
use crate::components::button::Button;

const DEFAULT_CELL: f64 = 44.0;

const MIN_CELL: f64 = 16.0;

const DEFAULT_DURATION_S: f64 = 9.0;

const MAJOR_EVERY: f64 = 4.0;

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

const EYE: &str = "perspective:240px;perspective-origin:50% 38%";

const FLOOR: &str = "height:460px;transform:rotateX(90deg)";

const MINOR_LINE: &str = "var(--border)";

const MAJOR_LINE: &str = "color-mix(in oklab, currentColor 55%, transparent)";

fn line_of(direction: &str, colour: &str) -> String {
    format!("linear-gradient({direction}, {colour} 1px, transparent 1px)")
}

fn lines_image() -> String {
    let lines = [
        line_of("to right", MAJOR_LINE),
        line_of("to bottom", MAJOR_LINE),
        line_of("to right", MINOR_LINE),
        line_of("to bottom", MINOR_LINE),
    ];
    lines.join(", ")
}

fn lines_of(cell: f64) -> String {
    let major = cell * MAJOR_EVERY;
    let major_tile = format!("{major}px {major}px");
    let minor_tile = format!("{cell}px {cell}px");
    let tiles = [
        major_tile.clone(),
        major_tile,
        minor_tile.clone(),
        minor_tile,
    ];
    let sizes = tiles.join(", ");
    let image = lines_image();
    format!(
        "top:-{major}px;background-image:{image};background-size:{sizes};background-position:0 100%"
    )
}

const RUN_BODY: &str = r#"(host) => {
__HELPERS__
const lines = host.firstElementChild?.firstElementChild;
if (!lines) {
  return;
}
const frames = [
  { transform: "translateY(0px)" },
  { transform: "translateY(__TRAVEL__px)" },
];
const run = lines.animate(frames, {
  duration: __DURATION__,
  easing: "linear",
  iterations: Infinity,
});
return runWhileShowing(host, [run]);
}"#;

fn body_of(should_reduce_motion: bool, cell: f64, duration_seconds: f64) -> Option<String> {
    if should_reduce_motion {
        return None;
    }
    let travel = cell * MAJOR_EVERY;
    let travel = travel.to_string();
    let duration = duration_seconds * 1000.0;
    let duration = duration.to_string();
    let helpers = loops_js();
    let body = RUN_BODY.replace("__HELPERS__", &helpers);
    let body = body.replace("__TRAVEL__", &travel);
    let body = body.replace("__DURATION__", &duration);
    Some(body)
}

#[component]
pub fn Background09() -> Element {
    let cycle = use_hue_cycle();
    let hue = cycle.hue();
    rsx! {
        DemoBand {
            title: "A floor that runs to the horizon",
            background: rsx! {
                PerspectiveGrid { hue }
            },
            Button { onclick: move |_| cycle.next_hue(), "Change hue" }
        }
    }
}

#[component]
fn PerspectiveGrid(
    #[props(into)] class: Option<String>,
    #[props(into, default = DEFAULT_HUE.to_string())] hue: String,
    #[props(default = DEFAULT_CELL)] size: f64,
    #[props(default = DEFAULT_DURATION_S)] duration: f64,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let cell = MIN_CELL.max(size);
    let body = body_of(should_reduce_motion(), cell, duration);
    let scene = use_scene(body);
    let caller_class = class.unwrap_or_default();
    let host_class = cn(&[HOST_CLASS, &caller_class]);
    rsx! {
        div {
            aria_hidden: "true",
            style: "{EYE};color:{hue}",
            class: host_class,
            "data-ndekoui-scene": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            div {
                style: FLOOR,
                class: "absolute -inset-x-3/4 bottom-0 origin-bottom [mask-image:linear-gradient(to_top,black_12%,transparent_92%)]",
                div {
                    style: lines_of(cell),
                    class: "absolute inset-x-0 bottom-0",
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
