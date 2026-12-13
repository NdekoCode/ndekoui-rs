//! An agent's turn in a conversation, for the thinking indicators.

use dioxus::prelude::*;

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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThinkingDemoAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

/// What an indicator of the demonstration shows.
#[derive(Clone, Debug, PartialEq)]
pub struct IndicatorState {
    pub label: String,
    pub is_done: bool,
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
    render_indicator: Callback<IndicatorState, Element>,
    /// A second mark after the agent's name, for a variant shown in a header.
    render_beside_name: Option<Callback<IndicatorState, Element>>,
) -> Element {
    let mut step_index = use_signal(|| 0_usize);
    let mut is_done = use_signal(|| false);
    let mut autoplay_steps = Vec::new();
    for index in 1..steps.len() {
        let next_label = AutoplayStep::new(LABEL_HOLD_MS, move || step_index.set(index));
        autoplay_steps.push(next_label);
    }
    let finish = AutoplayStep::new(LABEL_HOLD_MS, move || is_done.set(true));
    autoplay_steps.push(finish);
    let autoplay = use_autoplay(
        autoplay_steps,
        AutoplayOptions::new()
            .loop_after(DONE_HOLD_MS)
            .on_reset(move || {
                step_index.set(0);
                is_done.set(false);
            }),
    );
    let kept = use_kept_height();
    let choose = move |phase: String| {
        let is_done_chosen = phase == DONE;
        if is_done_chosen {
            is_done.set(true);
            return;
        }
        step_index.set(0);
        is_done.set(false);
    };
    let done = is_done();
    let index = step_index();
    let label = label_of(steps, index, done, done_label);
    let state = IndicatorState {
        label,
        is_done: done,
    };
    let beside = render_beside_name.map(|render| render.call(state.clone()));
    let indicator = render_indicator.call(state);
    let hidden = hidden_if(autoplay.is_autoplaying());
    let color = series_color_of(agent.series);
    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "bg-card hairline-ring ring-border flex w-full flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div { class: "flex min-w-0 items-center gap-2",
                    MeshTile { seed: agent.name, color }
                    p { class: "min-w-0 truncate text-[13px] font-medium", "{agent.name}" }
                    {beside}
                }
                div { "aria-hidden": hidden, class: "min-w-0 ps-7", {indicator} }
            }
            Segments {
                value: phase_of(done),
                segments: phases(),
                on_value_change: choose,
                label: "Indicator state",
                class: "w-full max-w-[13rem]",
            }
        }
    }
}
