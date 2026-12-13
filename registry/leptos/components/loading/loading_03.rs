use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::parts::loops::{Frame, LoopSpec, keyframes_json};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{use_loop_gate, use_loops};

/// The diamond: four points meeting at the centre, their tips 7 units out.
const DIAMOND: &str = "M12 5 19 12 12 19 5 12Z";

/// One point of the diamond, pointing up from the centre; it lengthens by
/// stretching along its axis.
const POINT: &str = "M12 12 8.5 8.5 12 5 15.5 8.5Z";

const TURN_CYCLE_MS: f64 = 1500.0;

/// Where in the cycle the quarter turn has come to rest.
const TURNED_AT: f64 = 0.42;

const GLINT_PEAK: f64 = 1.62;

const ECHO_PEAK: f64 = 1.22;

const RISE_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const FALL_EASING: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

/// Used where the browser cannot ease along a sampled curve.
const FALLBACK_TURN_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// A light spring: about 3% past the quarter turn, then still.
const SPRING_DAMPING: f64 = 0.75;

/// The spring's swing has fallen to a five-hundredth of its size by the end
/// of the turn.
const SPRING_DECAY_RATIO: f64 = 500.0;

const SPRING_SAMPLES: usize = 40;

/// The point that comes up to the top as the diamond turns, and the one
/// that comes down opposite it.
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

/// The spring as a `linear()` easing sampled along its curve.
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
    /// How long the point grows, as a share of its resting length.
    peak: f64,
    /// When it starts to grow, is longest and is back, as shares of the
    /// cycle.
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

/// The diamond snaps a quarter turn on a light spring; the point that comes
/// up to the top lengthens and draws back, and the one opposite it answers.
/// Its four points look alike, so each turn starts where the last one ended
/// and every point takes its turn at the top.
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

/// Under reduced motion the spark rests a quarter turn on, its top point
/// lit.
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
fn PointShape() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="currentColor" class=SHAPE>
            <path d=POINT></path>
        </svg>
    }
}

#[component]
fn SparkMark(
    size: ThinkingSize,
    is_done: Signal<bool>,
    can_loop: Signal<bool>,
    is_playing: Signal<bool>,
    is_still: Signal<bool>,
) -> impl IntoView {
    let spark_ref = NodeRef::<Span>::new();
    let pose = Memo::new(move |_| {
        let still = is_still.get();
        let done = is_done.get();
        let shows_still = still && !done;
        let pose = spark_pose_of(shows_still);
        (pose.turn, pose.glint, pose.echo)
    });
    use_loops(spark_ref, can_loop, is_playing, spark_specs);
    let layer = move || cn(&[SPARK_LAYER, spark_layer_of(is_done.get())]);
    let turn_style = move || pose.with(|(turn, _, _)| format!("transform: {turn}"));
    let glint_style = move || pose.with(|(_, glint, _)| format!("transform: {glint}"));
    let echo_style = move || pose.with(|(_, _, echo)| format!("transform: {echo}"));
    let mark_class = cn(&[MARK, mark_box_of(size)]);
    view! {
        <span aria-hidden="true" class=mark_class>
            <span node_ref=spark_ref class=layer>
                <span data-turn="" style=turn_style class="absolute inset-0">
                    <svg viewBox="0 0 24 24" fill="currentColor" class=SHAPE>
                        <path d=DIAMOND></path>
                    </svg>
                    <span data-glint="" style=glint_style class="absolute inset-0">
                        <PointShape />
                    </span>
                    <span data-echo="" style=echo_style class="absolute inset-0">
                        <PointShape />
                    </span>
                </span>
            </span>
            <Show when=move || is_done.get()>
                <DrawnCheck tone=DrawnCheckTone::Success class="size-full" />
            </Show>
        </span>
    }
}

/// A researcher's turn whose thinking spark walks through its labels and
/// lands on done.
#[component]
pub fn Loading03() -> impl IntoView {
    view! {
        <ThinkingDemo
            agent=AGENT
            steps=STEPS
            done_label="Findings ready"
            render_indicator=Callback::new(render_spark)
        />
    }
}

/// A thinking status: a small diamond in the text colour turns by quarter
/// turns on a light spring, and the point that comes up to the top glints
/// by lengthening, beside a label a soft light passes over. When the work
/// is done the diamond settles and a check draws itself in its place.
#[component]
fn ThinkingSpark(
    /// What the agent is doing, beside the mark and read by screen readers.
    #[prop(into, default = Signal::stored(DEFAULT_LABEL.to_string()))]
    label: Signal<String>,
    #[prop(optional)] size: ThinkingSize,
    /// The work is over: the mark lands on its done state and the label
    /// stops shimmering.
    #[prop(into, optional)]
    is_done: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_running = Signal::derive(move || !is_done.get());
    let gate = use_loop_gate(is_running);
    view! {
        <ThinkingStatus
            root=gate.node_ref
            label=label
            size=size
            is_done=is_done
            can_loop=gate.can_loop
            is_playing=gate.is_playing
            class=class
        >
            <SparkMark
                size=size
                is_done=is_done
                can_loop=gate.can_loop
                is_playing=gate.is_playing
                is_still=gate.is_still
            />
        </ThinkingStatus>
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

fn render_spark(state: IndicatorState) -> AnyView {
    view! { <ThinkingSpark label=state.label is_done=state.is_done size=ThinkingSize::Lg /> }
        .into_any()
}
