use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::parts::loops::{Frame, LoopSpec, keyframes_json};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{use_loop_gate, use_loops};

const BAR_COUNT: usize = 5;

/// How tall each bar grows at the top of its swell, from its resting pill:
/// the middle one most.
const PEAKS: [f64; BAR_COUNT] = [2.3, 2.9, 3.1, 2.8, 2.2];

/// Under reduced motion the wave rests on one moment of its swell.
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

/// The bars rise and fall one after the other, from the first to the last,
/// then breathe out together.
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
fn WaveMark(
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
    use_loops(bars_ref, can_loop, is_playing, swell_specs);
    let layer = move || cn(&[BARS_LAYER, bars_layer_of(is_done.get())]);
    let bars = (0..BAR_COUNT).map(|index| {
        let style = move || bar_style_of(index, shows_still());
        view! { <span data-bar="" style=style class=BAR></span> }
    });
    let bars = bars.collect_view();
    let mark_class = cn(&[MARK, mark_box_of(size)]);
    view! {
        <span aria-hidden="true" class=mark_class>
            <span node_ref=bars_ref class=layer>
                {bars}
            </span>
            <Show when=move || is_done.get()>
                <DrawnCheck tone=DrawnCheckTone::Success class="size-full" />
            </Show>
        </span>
    }
}

/// A writer's turn whose thinking wave walks through its labels and lands
/// on done, with a compact wave after its name.
#[component]
pub fn Loading02() -> impl IntoView {
    view! {
        <ThinkingDemo
            agent=AGENT
            steps=STEPS
            done_label="Reply ready"
            render_indicator=Callback::new(render_wave)
            render_beside_name=Callback::new(render_compact_wave)
        />
    }
}

/// A thinking status: five rounded bars swell one after the other, a small
/// wave that breathes, beside a label a soft light passes over. When the
/// work is done the bars settle and a check draws itself in their place.
#[component]
fn ThinkingWave(
    /// What the agent is doing, beside the mark and read by screen readers.
    #[prop(into, default = Signal::stored(DEFAULT_LABEL.to_string()))]
    label: Signal<String>,
    #[prop(optional)] size: ThinkingSize,
    /// The work is over: the mark lands on its done state and the label
    /// stops shimmering.
    #[prop(into, optional)]
    is_done: Signal<bool>,
    /// Only the wave, for a header or a button; the label is still read by
    /// screen readers.
    #[prop(optional)]
    is_compact: bool,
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
            shows_label=!is_compact
            class=class
        >
            <WaveMark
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
    name: "Writer",
    series: SeriesSlot::Two,
};

const STEPS: &[&str] = &["Thinking", "Reading the thread", "Drafting a reply"];

fn render_wave(state: IndicatorState) -> AnyView {
    view! { <ThinkingWave label=state.label is_done=state.is_done size=ThinkingSize::Lg /> }
        .into_any()
}

/// The compact wave after the agent's name, as a list of conversations
/// would show it.
fn render_compact_wave(state: IndicatorState) -> AnyView {
    view! {
        <span aria-hidden="true" class="flex">
            <ThinkingWave
                label=state.label
                is_done=state.is_done
                size=ThinkingSize::Sm
                is_compact=true
            />
        </span>
    }
    .into_any()
}
