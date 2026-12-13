//! An agent's turn in a conversation, for the thinking indicators.

use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::hidden_if;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::segments::{Segment, Segments};

const THINKING: &str = "thinking";

const DONE: &str = "done";

const LABEL_HOLD_MS: f64 = 1800.0;

const DONE_HOLD_MS: f64 = 2400.0;

/// The agent whose turn it is.
#[derive(Clone, Copy, Debug)]
pub struct ThinkingDemoAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

/// What an indicator of the demonstration shows.
#[derive(Clone, Copy)]
pub struct IndicatorState {
    pub label: Signal<String>,
    pub is_done: Signal<bool>,
}

fn phases() -> Vec<Segment> {
    vec![
        Segment::new(THINKING, "Thinking"),
        Segment::new(DONE, "Done"),
    ]
}

fn phase_of(is_done: bool) -> &'static str {
    if is_done {
        return DONE;
    }
    THINKING
}

fn label_of(steps: &[&str], step_index: usize, is_done: bool, done_label: &str) -> String {
    if is_done {
        return done_label.to_string();
    }
    let step = steps.get(step_index).copied();
    let step = step.unwrap_or_default();
    step.to_string()
}

/// `aria-hidden` as React writes it: `"true"`, or no attribute.
fn hidden_text_of(is_autoplaying: bool) -> Option<String> {
    let is_hidden = hidden_if(is_autoplaying);
    is_hidden.map(|hidden| hidden.to_string())
}

/// An agent's turn in a conversation: its name, then its status. The
/// demonstration walks the work through its labels, lands it on done,
/// holds, and starts again; the switch under the card lets a person do the
/// same.
#[component]
pub fn ThinkingDemo(
    agent: ThinkingDemoAgent,
    /// The labels the work goes through; the first one shows when it starts.
    steps: &'static [&'static str],
    done_label: &'static str,
    render_indicator: Callback<IndicatorState, AnyView>,
    /// A second mark after the agent's name, for a variant shown in a header.
    #[prop(optional)]
    render_beside_name: Option<Callback<IndicatorState, AnyView>>,
) -> impl IntoView {
    let step_index = RwSignal::new(0_usize);
    let is_done = RwSignal::new(false);
    let label = Signal::derive(move || {
        let index = step_index.get();
        let done = is_done.get();
        label_of(steps, index, done, done_label)
    });
    let state = IndicatorState {
        label,
        is_done: is_done.into(),
    };
    let start_over = move || {
        step_index.set(0);
        is_done.set(false);
    };
    let choose = Callback::new(move |phase: String| {
        let is_done_chosen = phase == DONE;
        if is_done_chosen {
            is_done.set(true);
            return;
        }
        start_over();
    });
    let mut autoplay_steps = Vec::new();
    for index in 1..steps.len() {
        let next_label = AutoplayStep::new(LABEL_HOLD_MS, move || step_index.set(index));
        autoplay_steps.push(next_label);
    }
    let finish = AutoplayStep::new(LABEL_HOLD_MS, move || is_done.set(true));
    autoplay_steps.push(finish);
    let options = AutoplayOptions::new()
        .loop_after(DONE_HOLD_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(autoplay_steps, options);
    use_kept_height(autoplay.node_ref);
    let is_autoplaying = autoplay.is_autoplaying;
    let hidden = move || hidden_text_of(is_autoplaying.get());
    let phase = Signal::derive(move || phase_of(is_done.get()).to_string());
    let color = series_color_of(agent.series);
    let beside = render_beside_name.map(|render| render.run(state));
    let indicator = render_indicator.run(state);
    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full max-w-[22rem] flex-col items-center gap-3"
        >
            <div class="bg-card hairline-ring ring-border flex w-full flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div class="flex min-w-0 items-center gap-2">
                    <MeshTile seed=agent.name color=color />
                    <p class="min-w-0 truncate text-[13px] font-medium">{agent.name}</p>
                    {beside}
                </div>
                <div aria-hidden=hidden class="min-w-0 ps-7">
                    {indicator}
                </div>
            </div>
            <Segments
                value=phase
                segments=phases()
                on_value_change=choose
                label="Indicator state"
                class="w-full max-w-[13rem]"
            />
        </div>
    }
}
