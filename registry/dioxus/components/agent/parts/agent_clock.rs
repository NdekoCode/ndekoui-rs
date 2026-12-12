#![allow(dead_code, reason = "each item uses only some of the clock pieces")]

use dioxus::prelude::*;

use crate::components::lib::agent_run::{AgentStatus, RunAgent};
use crate::components::ui::live_duration::LiveDuration;

/// Whether the agent's clock still ticks: it runs, or waits on a person.
pub fn is_live_agent(agent: &RunAgent) -> bool {
    let is_running = agent.status == AgentStatus::Running;
    let is_waiting = agent.status == AgentStatus::Waiting;
    is_running || is_waiting
}

/// A duration that ticks keeps its width, so nothing beside it shifts ten
/// times a second.
#[component]
pub fn AgentClock(agent: RunAgent) -> Element {
    let has_started = agent.started_at.is_some();
    if !has_started {
        return rsx! {
            span { "Not started" }
        };
    }
    rsx! {
        LiveDuration {
            item: agent.timespan(),
            is_running: is_live_agent(&agent),
            class: "inline-block min-w-8",
        }
    }
}
