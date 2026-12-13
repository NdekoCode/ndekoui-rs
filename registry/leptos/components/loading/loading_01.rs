use leptos::html::Span;
use leptos::prelude::*;
use leptos::svg::{Circle, Path};
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::SeriesSlot;

use super::parts::done_mark::{DoneLayer, use_drawn_stroke};
use super::parts::loops::{Frame, LoopSpec, keyframes_json};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{use_loop_gate, use_loops};

const DOT_COUNT: usize = 8;

const TURN_DEG: f64 = 360.0 / 8.0;

const WOBBLE_LAP_MS: f64 = 1200.0;

const DOT_STEP_MS: f64 = WOBBLE_LAP_MS / 8.0;

/// Reaches are in dot sizes, so the same keyframes serve every size of the
/// mark.
const REST_REACH: f64 = -200.0;

const OUT_REACH: f64 = -258.0;

const IN_REACH: f64 = -186.0;

const REST_OPACITY: f64 = 0.35;

const RISE_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const SWAY_EASING: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

const DOT_SELECTOR: &str = "[data-dot]";

const DOTS_LAYER: &str = "absolute inset-0 transition-opacity ease-(--ease-out-strong)";

const DOT: &str = "bg-primary absolute top-1/2 left-1/2 -mt-[8%] -ml-[8%] size-[16%] rounded-full";

#[derive(Clone, Copy)]
struct DotPose {
    reach: f64,
    scale: f64,
    opacity: f64,
}

const REST_POSE: DotPose = DotPose {
    reach: REST_REACH,
    scale: 1.0,
    opacity: REST_OPACITY,
};

/// Under reduced motion the ring rests on one moment of its wobble, the
/// bulge near the top right.
const STILL_POSES: [DotPose; DOT_COUNT] = [
    DotPose {
        reach: -192.0,
        scale: 0.96,
        opacity: 0.6,
    },
    DotPose {
        reach: -250.0,
        scale: 1.1,
        opacity: 1.0,
    },
    DotPose {
        reach: -234.0,
        scale: 1.06,
        opacity: 0.8,
    },
    DotPose {
        reach: -210.0,
        scale: 1.02,
        opacity: 0.5,
    },
    REST_POSE,
    REST_POSE,
    REST_POSE,
    DotPose {
        reach: -196.0,
        scale: 0.98,
        opacity: 0.45,
    },
];

fn transform_of(index: usize, reach: f64, scale: f64) -> String {
    let angle = index as f64 * TURN_DEG;
    format!("rotate({angle}deg) translateY({reach}%) scale({scale})")
}

fn wobble_keyframes_of(index: usize) -> String {
    let rest = transform_of(index, REST_REACH, 1.0);
    let out = transform_of(index, OUT_REACH, 1.12);
    let back = transform_of(index, IN_REACH, 0.94);
    let frames = [
        Frame {
            transform: Some(rest.clone()),
            opacity: Some(REST_OPACITY),
            offset: 0.0,
            easing: Some(RISE_EASING),
        },
        Frame {
            transform: Some(out),
            opacity: Some(1.0),
            offset: 0.2,
            easing: Some(SWAY_EASING),
        },
        Frame {
            transform: Some(back),
            opacity: Some(0.6),
            offset: 0.42,
            easing: Some(SWAY_EASING),
        },
        Frame {
            transform: Some(rest.clone()),
            opacity: Some(REST_OPACITY),
            offset: 0.62,
            easing: None,
        },
        Frame {
            transform: Some(rest),
            opacity: Some(REST_OPACITY),
            offset: 1.0,
            easing: None,
        },
    ];
    keyframes_json(&frames)
}

/// Each dot pushes out from the ring and sways back in turn, so a bulge
/// travels round it.
fn wobble_specs() -> Vec<LoopSpec> {
    let mut specs = Vec::new();
    for index in 0..DOT_COUNT {
        let delay_ms = index as f64 * DOT_STEP_MS;
        let spec = LoopSpec {
            selector: DOT_SELECTOR,
            index,
            keyframes: wobble_keyframes_of(index),
            fallback: None,
            duration_ms: WOBBLE_LAP_MS,
            delay_ms,
        };
        specs.push(spec);
    }
    specs
}

fn pose_of(index: usize, shows_still: bool) -> DotPose {
    if shows_still {
        return STILL_POSES[index];
    }
    REST_POSE
}

fn dot_style_of(index: usize, shows_still: bool) -> String {
    let pose = pose_of(index, shows_still);
    let transform = transform_of(index, pose.reach, pose.scale);
    format!("transform: {transform}; opacity: {}", pose.opacity)
}

fn dots_layer_of(is_done: bool) -> &'static str {
    if is_done {
        return "opacity-0 duration-150";
    }
    "opacity-100 duration-200"
}

/// The ring drawing itself closed round a check.
#[component]
fn RingStrokes() -> impl IntoView {
    let ring = use_drawn_stroke::<Circle>(0.42, 0.0);
    let check = use_drawn_stroke::<Path>(0.26, 0.24);
    view! {
        <circle
            node_ref=ring
            cx="12"
            cy="12"
            r="7.7"
            stroke-width="1.75"
            transform="rotate(-90 12 12)"
            pathLength="1"
            stroke-dashoffset="0"
            stroke-dasharray="1 1"
        ></circle>
        <path
            node_ref=check
            d="M8.9 12.3 11 14.4 15.1 10"
            stroke-width="1.75"
            pathLength="1"
            stroke-dashoffset="0"
            stroke-dasharray="1 1"
        ></path>
    }
}

#[component]
fn RingMark(
    size: ThinkingSize,
    is_done: Signal<bool>,
    can_loop: Signal<bool>,
    is_playing: Signal<bool>,
    is_still: Signal<bool>,
) -> impl IntoView {
    let dots_ref = NodeRef::<Span>::new();
    let shows_still = move || {
        let still = is_still.get();
        let done = is_done.get();
        still && !done
    };
    use_loops(dots_ref, can_loop, is_playing, wobble_specs);
    let layer = move || cn(&[DOTS_LAYER, dots_layer_of(is_done.get())]);
    let dots = (0..DOT_COUNT).map(|index| {
        let style = move || dot_style_of(index, shows_still());
        view! { <span data-dot="" style=style class=DOT></span> }
    });
    let dots = dots.collect_view();
    let mark_class = cn(&["relative shrink-0", mark_box_of(size)]);
    view! {
        <span aria-hidden="true" class=mark_class>
            <span node_ref=dots_ref class=layer>
                {dots}
            </span>
            <DoneLayer is_shown=is_done>
                <RingStrokes />
            </DoneLayer>
        </span>
    }
}

/// A planner's turn whose thinking ring walks through its labels and lands
/// on done.
#[component]
pub fn Loading01() -> impl IntoView {
    view! {
        <ThinkingDemo
            agent=AGENT
            steps=STEPS
            done_label="Plan ready"
            render_indicator=Callback::new(render_ring)
        />
    }
}

/// A thinking status: eight dots on a ring push out and sway back in turn,
/// so a bulge travels round it, beside a label a soft light passes over.
/// When the work is done the dots fade as the ring draws itself closed
/// round a check.
#[component]
fn ThinkingRing(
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
            <RingMark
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
    name: "Planner",
    series: SeriesSlot::One,
};

const STEPS: &[&str] = &["Thinking", "Reading the brief", "Weighing three options"];

fn render_ring(state: IndicatorState) -> AnyView {
    view! { <ThinkingRing label=state.label is_done=state.is_done size=ThinkingSize::Lg /> }
        .into_any()
}
