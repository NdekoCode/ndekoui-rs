#![allow(dead_code, reason = "each item uses only some of the clock pieces")]

use leptos::prelude::*;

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
pub fn AgentClock(#[prop(into)] agent: Signal<RunAgent>) -> impl IntoView {
    let has_started = Memo::new(move |_| agent.with(|agent| agent.started_at.is_some()));
    let item = Signal::derive(move || agent.with(|agent| agent.timespan()));
    let is_running = Signal::derive(move || agent.with(is_live_agent));
    move || {
        if !has_started.get() {
            return view! { <span>"Not started"</span> }.into_any();
        }
        view! { <LiveDuration item=item is_running=is_running class="inline-block min-w-8" /> }
            .into_any()
    }
}
