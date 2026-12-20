use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::agent_run::SeriesSlot;
use crate::components::speech_envelope::noise_at;

use self::parts::done_mark::{DoneLayer, use_drawn_stroke};
use self::parts::loops::{Frame, LoopSpec, keyframes_json};
use self::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use self::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use self::parts::use_loops::{use_loop_gate, use_loops};

const BAR_COUNT: usize = 5;

/// The visor holds five bars, each a dot at rest, placed in hundredths of
/// the mark: the drawing is 24 units wide, the bars 1.5 units, centred 2.4
/// units apart on the visor's middle line.
const BAR_LEFTS: [&str; BAR_COUNT] = ["26.875%", "36.875%", "46.875%", "56.875%", "66.875%"];

const BAR_TOP: &str = "47.917%";

const BAR_SIZE: &str = "6.25%";

/// The tallest each bar kicks, from its resting dot: the visor narrows at
/// its ends, so the end bars stay shorter.
const BAR_REACH: [f64; BAR_COUNT] = [2.1, 2.7, 2.8, 2.6, 2.0];

/// Each bar keeps its own rhythm, so the meter never moves as one block.
const BAR_CYCLES_MS: [f64; BAR_COUNT] = [880.0, 1060.0, 940.0, 1140.0, 1000.0];

const BAR_DELAYS_MS: [f64; BAR_COUNT] = [0.0, 140.0, 60.0, 200.0, 100.0];

/// Under reduced motion the visor rests on one reading of its meter.
const STILL_SCALES: [f64; BAR_COUNT] = [1.5, 2.3, 1.8, 2.5, 1.3];

struct Beat {
    kick: f64,
    fall: f64,
}

/// A meter kicks up fast and falls back slowly, three times a cycle; the
/// numbers place them in the cycle.
const BEATS: [Beat; 3] = [
    Beat {
        kick: 0.08,
        fall: 0.3,
    },
    Beat {
        kick: 0.4,
        fall: 0.62,
    },
    Beat {
        kick: 0.72,
        fall: 0.92,
    },
];

/// What is left of a kick once the bar has fallen back.
const FALLEN_SHARE: f64 = 0.25;

const METER_SEED: f64 = 7.0;

const KICK_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const FALL_EASING: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

const REST: &str = "scaleY(1)";

const BAR_SELECTOR: &str = "[data-bar]";

const BARS_LAYER: &str = "absolute inset-0 transition-opacity ease-(--ease-out-strong)";

fn scale_of(scale: f64) -> String {
    format!("scaleY({scale})")
}

fn meter_keyframes_of(index: usize) -> String {
    let reach = BAR_REACH[index];
    let mut frames = vec![Frame {
        transform: Some(REST.to_string()),
        offset: 0.0,
        easing: Some(KICK_EASING),
        ..Frame::default()
    }];
    for (beat_index, beat) in BEATS.iter().enumerate() {
        let place = index * BEATS.len() + beat_index;
        let noise = noise_at(place as f64, METER_SEED);
        let strength = 0.45 + 0.55 * noise;
        let kicked = 1.0 + (reach - 1.0) * strength;
        let fallen = 1.0 + (kicked - 1.0) * FALLEN_SHARE;
        let kick = Frame {
            transform: Some(scale_of(kicked)),
            offset: beat.kick,
            easing: Some(FALL_EASING),
            ..Frame::default()
        };
        frames.push(kick);
        let fall = Frame {
            transform: Some(scale_of(fallen)),
            offset: beat.fall,
            easing: Some(KICK_EASING),
            ..Frame::default()
        };
        frames.push(fall);
    }
    let end = Frame {
        transform: Some(REST.to_string()),
        offset: 1.0,
        ..Frame::default()
    };
    frames.push(end);
    keyframes_json(&frames)
}

/// The five bars of the visor bounce like a level meter, each on its own
/// rhythm.
fn meter_specs() -> Vec<LoopSpec> {
    let mut specs = Vec::new();
    for index in 0..BAR_COUNT {
        let spec = LoopSpec {
            selector: BAR_SELECTOR,
            index,
            keyframes: meter_keyframes_of(index),
            fallback: None,
            duration_ms: BAR_CYCLES_MS[index],
            delay_ms: BAR_DELAYS_MS[index],
        };
        specs.push(spec);
    }
    specs
}

fn bar_transform_of(index: usize, shows_still: bool) -> String {
    if !shows_still {
        return REST.to_string();
    }
    scale_of(STILL_SCALES[index])
}

fn bar_style_of(index: usize, shows_still: bool) -> String {
    let left = BAR_LEFTS[index];
    let transform = bar_transform_of(index, shows_still);
    format!(
        "left: {left}; top: {BAR_TOP}; width: {BAR_SIZE}; height: {BAR_SIZE}; transform: {transform}"
    )
}

fn bars_layer_of(is_done: bool) -> &'static str {
    if is_done {
        return "opacity-0 duration-150";
    }
    "opacity-100 duration-200"
}

#[component]
fn Helmet() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            class: "text-foreground absolute inset-0 size-full",
            path {
                "d": "M3.5 19.5V12a8.5 8.5 0 0 1 17 0v7.5",
                "stroke-width": "1.75",
            }
            path { "d": "M2.75 19.5h18.5", "stroke-width": "1.75" }
            rect {
                "x": "5.5",
                "y": "8.75",
                "width": "13",
                "height": "7",
                "rx": "3.5",
                "stroke-width": "1.5",
                class: "fill-foreground/[0.06]",
            }
        }
    }
}

/// The check the visor holds once the work is done.
#[component]
fn VisorCheckStroke() -> Element {
    let check = use_drawn_stroke(0.28, 0.12);
    rsx! {
        path {
            "d": "M9.6 12.5 11.3 14.2 14.6 10.6",
            "stroke-width": "1.5",
            "pathLength": "1",
            "stroke-dashoffset": "0",
            "stroke-dasharray": check.dash_array(),
            "data-ndekoui-stroke": check.mark(),
            onmounted: move |event| check.on_mounted(event),
        }
    }
}

#[component]
fn VisorMark(size: ThinkingSize, is_done: bool, can_loop: bool, is_still: bool) -> Element {
    let looped = use_loops(can_loop, meter_specs);
    let shows_still = is_still && !is_done;
    let layer = cn(&[BARS_LAYER, bars_layer_of(is_done)]);
    let mark_class = cn(&["relative shrink-0", mark_box_of(size)]);
    rsx! {
        span { "aria-hidden": "true", class: mark_class,
            Helmet {}
            span {
                class: layer,
                "data-ndekoui-loops": looped.mark(),
                onmounted: move |event| looped.on_mounted(event),
                for index in 0..BAR_COUNT {
                    span {
                        key: "{index}",
                        "data-bar": "",
                        style: bar_style_of(index, shows_still),
                        class: "bg-primary absolute rounded-full",
                    }
                }
            }
            DoneLayer { is_shown: is_done, VisorCheckStroke {} }
        }
    }
}

/// A reviewer's turn whose thinking visor walks through its labels and
/// lands on done.
#[component]
pub fn Loading04() -> Element {
    rsx! {
        ThinkingDemo {
            agent: AGENT,
            steps: STEPS,
            done_label: "Notes ready",
            render_indicator: render_visor,
        }
    }
}

/// A thinking status: a small helmet drawn in the text colour whose visor
/// shows a voice meter, five bars that bounce each on its own rhythm,
/// beside a label a soft light passes over. When the work is done the meter
/// settles and the visor holds a check.
#[component]
fn ThinkingVisor(
    /// What the agent is doing, beside the mark and read by screen readers.
    #[props(into, default = DEFAULT_LABEL.to_string())]
    label: String,
    #[props(default)] size: ThinkingSize,
    /// The work is over: the mark lands on its done state and the label
    /// stops shimmering.
    #[props(default)]
    is_done: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let gate = use_loop_gate(!is_done);
    rsx! {
        ThinkingStatus {
            label,
            size,
            is_done,
            can_loop: gate.can_loop,
            class,
            VisorMark {
                size,
                is_done,
                can_loop: gate.can_loop,
                is_still: gate.is_still,
            }
        }
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Reviewer",
    series: SeriesSlot::Four,
};

const STEPS: &[&str] = &[
    "Thinking",
    "Listening to the Goma call",
    "Noting the action items",
];

fn render_visor(state: IndicatorState) -> Element {
    rsx! {
        ThinkingVisor {
            label: state.label,
            is_done: state.is_done,
            size: ThinkingSize::Lg,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
