use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::agent_run::SeriesSlot;
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};

use self::parts::loops::{Frame, LoopSpec, keyframes_json};
use self::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use self::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use self::parts::use_loops::{use_loop_gate, use_loops};

const BAR_COUNT: usize = 5;

const PEAKS: [f64; BAR_COUNT] = [2.3, 2.9, 3.1, 2.8, 2.2];

const STILL_SCALES: [f64; BAR_COUNT] = [1.5, 2.6, 3.1, 2.1, 1.3];

const SWELL_MS: f64 = 1150.0;

const BAR_STEP_MS: f64 = 120.0;

const RISE_EASING: &str = "cubic-bezier(0.33, 0, 0.2, 1)";

const FALL_EASING: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

const REST: &str = "scaleY(1)";

const BAR_SELECTOR: &str = "[data-bar]";

const MARK: &str = "relative grid shrink-0 place-items-center";

const BARS_LAYER: &str = "absolute inset-0 flex items-center justify-between transition-opacity ease-(--ease-out-strong)";

const BAR: &str = "bg-primary h-[32%] w-[13%] rounded-full";

fn scale_of(scale: f64) -> String {
    format!("scaleY({scale})")
}

fn swell_keyframes_of(peak: f64) -> String {
    let frames = [
        Frame {
            transform: Some(REST.to_string()),
            offset: 0.0,
            easing: Some(RISE_EASING),
            ..Frame::default()
        },
        Frame {
            transform: Some(scale_of(peak)),
            offset: 0.3,
            easing: Some(FALL_EASING),
            ..Frame::default()
        },
        Frame {
            transform: Some(REST.to_string()),
            offset: 0.68,
            ..Frame::default()
        },
        Frame {
            transform: Some(REST.to_string()),
            offset: 1.0,
            ..Frame::default()
        },
    ];
    keyframes_json(&frames)
}

fn swell_specs() -> Vec<LoopSpec> {
    let mut specs = Vec::new();
    for (index, peak) in PEAKS.into_iter().enumerate() {
        let delay_ms = index as f64 * BAR_STEP_MS;
        let spec = LoopSpec {
            selector: BAR_SELECTOR,
            index,
            keyframes: swell_keyframes_of(peak),
            fallback: None,
            duration_ms: SWELL_MS,
            delay_ms,
        };
        specs.push(spec);
    }
    specs
}

fn bar_style_of(index: usize, shows_still: bool) -> String {
    if !shows_still {
        return format!("transform: {REST}");
    }
    let scale = scale_of(STILL_SCALES[index]);
    format!("transform: {scale}")
}

fn bars_layer_of(is_done: bool) -> &'static str {
    if is_done {
        return "opacity-0 duration-150";
    }
    "opacity-100 duration-200"
}

#[component]
fn WaveMark(size: ThinkingSize, is_done: bool, can_loop: bool, is_still: bool) -> Element {
    let looped = use_loops(can_loop, swell_specs);
    let shows_still = is_still && !is_done;
    let layer = cn(&[BARS_LAYER, bars_layer_of(is_done)]);
    let mark_class = cn(&[MARK, mark_box_of(size)]);
    rsx! {
        span { "aria-hidden": "true", class: mark_class,
            span {
                class: layer,
                "data-ndekoui-loops": looped.mark(),
                onmounted: move |event| looped.on_mounted(event),
                for index in 0..BAR_COUNT {
                    span {
                        key: "{index}",
                        "data-bar": "",
                        style: bar_style_of(index, shows_still),
                        class: BAR,
                    }
                }
            }
            if is_done {
                DrawnCheck { tone: DrawnCheckTone::Success, class: "size-full" }
            }
        }
    }
}

#[component]
pub fn Loading02() -> Element {
    rsx! {
        ThinkingDemo {
            agent: AGENT,
            steps: STEPS,
            done_label: "Reply ready",
            render_indicator: render_wave,
            render_beside_name: render_compact_wave,
        }
    }
}

#[component]
fn ThinkingWave(
    #[props(into, default = DEFAULT_LABEL.to_string())] label: String,
    #[props(default)] size: ThinkingSize,
    #[props(default)] is_done: bool,
    #[props(default)] is_compact: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let gate = use_loop_gate(!is_done);
    rsx! {
        ThinkingStatus {
            label,
            size,
            is_done,
            can_loop: gate.can_loop,
            shows_label: !is_compact,
            class,
            WaveMark {
                size,
                is_done,
                can_loop: gate.can_loop,
                is_still: gate.is_still,
            }
        }
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Writer",
    series: SeriesSlot::Two,
};

const STEPS: &[&str] = &["Thinking", "Reading the thread", "Drafting a reply"];

fn render_wave(state: IndicatorState) -> Element {
    rsx! {
        ThinkingWave {
            label: state.label,
            is_done: state.is_done,
            size: ThinkingSize::Lg,
        }
    }
}

fn render_compact_wave(state: IndicatorState) -> Element {
    rsx! {
        span { "aria-hidden": "true", class: "flex",
            ThinkingWave {
                label: state.label,
                is_done: state.is_done,
                size: ThinkingSize::Sm,
                is_compact: true,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
