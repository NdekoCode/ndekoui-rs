use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::agent_run::SeriesSlot;
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};

use self::parts::loops::{Frame, LoopSpec, keyframes_json};
use self::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use self::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use self::parts::use_loops::{use_loop_gate, use_loops};

const DIAMOND: &str = "M12 5 19 12 12 19 5 12Z";

const POINT: &str = "M12 12 8.5 8.5 12 5 15.5 8.5Z";

const TURN_CYCLE_MS: f64 = 1500.0;

const TURNED_AT: f64 = 0.42;

const GLINT_PEAK: f64 = 1.62;

const ECHO_PEAK: f64 = 1.22;

const RISE_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const FALL_EASING: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

const FALLBACK_TURN_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const SPRING_DAMPING: f64 = 0.75;

const SPRING_DECAY_RATIO: f64 = 500.0;

const SPRING_SAMPLES: usize = 40;

const GLINT_ANGLE: f64 = 270.0;

const ECHO_ANGLE: f64 = 90.0;

const TURNED: &str = "rotate(90deg)";

const UNTURNED: &str = "rotate(0deg)";

const MARK: &str = "relative grid shrink-0 place-items-center";

const SPARK_LAYER: &str =
    "text-foreground absolute inset-0 transition-opacity ease-(--ease-out-strong)";

const SHAPE: &str = "absolute inset-0 size-full";

fn spring_at(progress: f64) -> f64 {
    let decay = SPRING_DECAY_RATIO.ln();
    let damping_share = SPRING_DAMPING * SPRING_DAMPING;
    let undamped = (1.0 - damping_share).sqrt();
    let frequency = (decay / SPRING_DAMPING) * undamped;
    let ratio = SPRING_DAMPING / undamped;
    let angle = frequency * progress;
    let envelope = (-decay * progress).exp();
    let swing = angle.cos() + ratio * angle.sin();
    1.0 - envelope * swing
}

fn spring_easing() -> String {
    let mut points = Vec::new();
    for index in 0..SPRING_SAMPLES {
        let progress = index as f64 / SPRING_SAMPLES as f64;
        let value = spring_at(progress);
        let point = format!("{value:.4}");
        points.push(point);
    }
    points.push("1".to_string());
    let joined = points.join(", ");
    format!("linear({joined})")
}

fn point_transform_of(angle: f64, length: f64) -> String {
    format!("rotate({angle}deg) scaleY({length})")
}

fn turn_keyframes_of(easing: &str) -> String {
    let frames = [
        Frame {
            transform: Some(UNTURNED.to_string()),
            offset: 0.0,
            easing: Some(easing),
            ..Frame::default()
        },
        Frame {
            transform: Some(TURNED.to_string()),
            offset: TURNED_AT,
            ..Frame::default()
        },
        Frame {
            transform: Some(TURNED.to_string()),
            offset: 1.0,
            ..Frame::default()
        },
    ];
    keyframes_json(&frames)
}

#[derive(Clone, Copy)]
struct Glint {
    angle: f64,
    peak: f64,
    rises_at: f64,
    peaks_at: f64,
    rests_at: f64,
}

const TOP_GLINT: Glint = Glint {
    angle: GLINT_ANGLE,
    peak: GLINT_PEAK,
    rises_at: 0.2,
    peaks_at: 0.44,
    rests_at: 0.8,
};

const BOTTOM_GLINT: Glint = Glint {
    angle: ECHO_ANGLE,
    peak: ECHO_PEAK,
    rises_at: 0.24,
    peaks_at: 0.46,
    rests_at: 0.76,
};

fn glint_keyframes_of(glint: Glint) -> String {
    let rest = point_transform_of(glint.angle, 1.0);
    let longest = point_transform_of(glint.angle, glint.peak);
    let frames = [
        Frame {
            transform: Some(rest.clone()),
            offset: 0.0,
            ..Frame::default()
        },
        Frame {
            transform: Some(rest.clone()),
            offset: glint.rises_at,
            easing: Some(RISE_EASING),
            ..Frame::default()
        },
        Frame {
            transform: Some(longest),
            offset: glint.peaks_at,
            easing: Some(FALL_EASING),
            ..Frame::default()
        },
        Frame {
            transform: Some(rest.clone()),
            offset: glint.rests_at,
            ..Frame::default()
        },
        Frame {
            transform: Some(rest),
            offset: 1.0,
            ..Frame::default()
        },
    ];
    keyframes_json(&frames)
}

fn loop_of(selector: &'static str, keyframes: String, fallback: Option<String>) -> LoopSpec {
    LoopSpec {
        selector,
        index: 0,
        keyframes,
        fallback,
        duration_ms: TURN_CYCLE_MS,
        delay_ms: 0.0,
    }
}

fn spark_specs() -> Vec<LoopSpec> {
    let spring = spring_easing();
    let turn = turn_keyframes_of(&spring);
    let plain_turn = turn_keyframes_of(FALLBACK_TURN_EASING);
    let glint = glint_keyframes_of(TOP_GLINT);
    let echo = glint_keyframes_of(BOTTOM_GLINT);
    vec![
        loop_of("[data-turn]", turn, Some(plain_turn)),
        loop_of("[data-glint]", glint, None),
        loop_of("[data-echo]", echo, None),
    ]
}

struct SparkPose {
    turn: &'static str,
    glint: String,
    echo: String,
}

fn rest_pose() -> SparkPose {
    SparkPose {
        turn: UNTURNED,
        glint: point_transform_of(GLINT_ANGLE, 1.0),
        echo: point_transform_of(ECHO_ANGLE, 1.0),
    }
}

fn still_pose() -> SparkPose {
    SparkPose {
        turn: TURNED,
        glint: point_transform_of(GLINT_ANGLE, 1.5),
        echo: point_transform_of(ECHO_ANGLE, 1.16),
    }
}

fn spark_pose_of(shows_still: bool) -> SparkPose {
    if shows_still {
        return still_pose();
    }
    rest_pose()
}

fn spark_layer_of(is_done: bool) -> &'static str {
    if is_done {
        return "opacity-0 duration-150";
    }
    "opacity-100 duration-200"
}

#[component]
fn PointShape() -> Element {
    rsx! {
        svg { "viewBox": "0 0 24 24", fill: "currentColor", class: SHAPE,
            path { "d": POINT }
        }
    }
}

#[component]
fn SparkMark(size: ThinkingSize, is_done: bool, can_loop: bool, is_still: bool) -> Element {
    let looped = use_loops(can_loop, spark_specs);
    let shows_still = is_still && !is_done;
    let pose = spark_pose_of(shows_still);
    let turn_style = format!("transform: {}", pose.turn);
    let glint_style = format!("transform: {}", pose.glint);
    let echo_style = format!("transform: {}", pose.echo);
    let layer = cn(&[SPARK_LAYER, spark_layer_of(is_done)]);
    let mark_class = cn(&[MARK, mark_box_of(size)]);
    rsx! {
        span { "aria-hidden": "true", class: mark_class,
            span {
                class: layer,
                "data-ndekoui-loops": looped.mark(),
                onmounted: move |event| looped.on_mounted(event),
                span {
                    "data-turn": "",
                    style: turn_style,
                    class: "absolute inset-0",
                    svg {
                        "viewBox": "0 0 24 24",
                        fill: "currentColor",
                        class: SHAPE,
                        path { "d": DIAMOND }
                    }
                    span {
                        "data-glint": "",
                        style: glint_style,
                        class: "absolute inset-0",
                        PointShape {}
                    }
                    span {
                        "data-echo": "",
                        style: echo_style,
                        class: "absolute inset-0",
                        PointShape {}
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
pub fn Loading03() -> Element {
    rsx! {
        ThinkingDemo {
            agent: AGENT,
            steps: STEPS,
            done_label: "Findings ready",
            render_indicator: render_spark,
        }
    }
}

#[component]
fn ThinkingSpark(
    #[props(into, default = DEFAULT_LABEL.to_string())] label: String,
    #[props(default)] size: ThinkingSize,
    #[props(default)] is_done: bool,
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
            SparkMark {
                size,
                is_done,
                can_loop: gate.can_loop,
                is_still: gate.is_still,
            }
        }
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Researcher",
    series: SeriesSlot::Three,
};

const STEPS: &[&str] = &[
    "Thinking",
    "Searching the sources",
    "Comparing the findings",
];

fn render_spark(state: IndicatorState) -> Element {
    rsx! {
        ThinkingSpark {
            label: state.label,
            is_done: state.is_done,
            size: ThinkingSize::Lg,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
