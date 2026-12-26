use leptos::html::Span;
use leptos::prelude::*;
use leptos::svg::Path;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::speech_envelope::noise_at;

use super::parts::done_mark::{DoneLayer, use_drawn_stroke};
use super::parts::loops::{Frame, LoopSpec, keyframes_json};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{use_loop_gate, use_loops};

const BAR_COUNT: usize = 5;

const BAR_LEFTS: [&str; BAR_COUNT] = ["26.875%", "36.875%", "46.875%", "56.875%", "66.875%"];

const BAR_TOP: &str = "47.917%";

const BAR_SIZE: &str = "6.25%";

const BAR_REACH: [f64; BAR_COUNT] = [2.1, 2.7, 2.8, 2.6, 2.0];

const BAR_CYCLES_MS: [f64; BAR_COUNT] = [880.0, 1060.0, 940.0, 1140.0, 1000.0];

const BAR_DELAYS_MS: [f64; BAR_COUNT] = [0.0, 140.0, 60.0, 200.0, 100.0];

const STILL_SCALES: [f64; BAR_COUNT] = [1.5, 2.3, 1.8, 2.5, 1.3];

struct Beat {
    kick: f64,
    fall: f64,
}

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
fn Helmet() -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="text-foreground absolute inset-0 size-full"
        >
            <path d="M3.5 19.5V12a8.5 8.5 0 0 1 17 0v7.5" stroke-width="1.75"></path>
            <path d="M2.75 19.5h18.5" stroke-width="1.75"></path>
            <rect
                x="5.5"
                y="8.75"
                width="13"
                height="7"
                rx="3.5"
                stroke-width="1.5"
                class="fill-foreground/[0.06]"
            ></rect>
        </svg>
    }
}

#[component]
fn VisorCheckStroke() -> impl IntoView {
    let check = use_drawn_stroke::<Path>(0.28, 0.12);
    view! {
        <path
            node_ref=check
            d="M9.6 12.5 11.3 14.2 14.6 10.6"
            stroke-width="1.5"
            pathLength="1"
            stroke-dashoffset="0"
            stroke-dasharray="1 1"
        ></path>
    }
}

#[component]
fn VisorMark(
    size: ThinkingSize,
    is_done: Signal<bool>,
    can_loop: Signal<bool>,
    is_playing: Signal<bool>,
    is_still: Signal<bool>,
) -> impl IntoView {
    let bars_ref = NodeRef::<Span>::new();
    let shows_still = move || {
        let still = is_still.get();
        let done = is_done.get();
        still && !done
    };
    use_loops(bars_ref, can_loop, is_playing, meter_specs);
    let layer = move || cn(&[BARS_LAYER, bars_layer_of(is_done.get())]);
    let bars = (0..BAR_COUNT).map(|index| {
        let style = move || bar_style_of(index, shows_still());
        view! { <span data-bar="" style=style class="bg-primary absolute rounded-full"></span> }
    });
    let bars = bars.collect_view();
    let mark_class = cn(&["relative shrink-0", mark_box_of(size)]);
    view! {
        <span aria-hidden="true" class=mark_class>
            <Helmet />
            <span node_ref=bars_ref class=layer>
                {bars}
            </span>
            <DoneLayer is_shown=is_done>
                <VisorCheckStroke />
            </DoneLayer>
        </span>
    }
}

#[component]
pub fn Loading04() -> impl IntoView {
    view! {
        <ThinkingDemo
            agent=AGENT
            steps=STEPS
            done_label="Notes ready"
            render_indicator=Callback::new(render_visor)
        />
    }
}

#[component]
fn ThinkingVisor(
    #[prop(into, default = Signal::stored(DEFAULT_LABEL.to_string()))] label: Signal<String>,
    #[prop(optional)] size: ThinkingSize,
    #[prop(into, optional)] is_done: Signal<bool>,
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
            <VisorMark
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
    name: "Reviewer",
    series: SeriesSlot::Four,
};

const STEPS: &[&str] = &[
    "Thinking",
    "Listening to the Goma call",
    "Noting the action items",
];

fn render_visor(state: IndicatorState) -> AnyView {
    view! { <ThinkingVisor label=state.label is_done=state.is_done size=ThinkingSize::Lg /> }
        .into_any()
}
