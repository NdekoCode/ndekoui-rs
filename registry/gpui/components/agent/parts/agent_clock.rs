use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{AgentStatus, RunAgent};
use crate::components::ui::live_duration::LiveDuration;

pub fn is_live_agent(agent: &RunAgent) -> bool {
    let is_running = agent.status == AgentStatus::Running;
    let is_waiting = agent.status == AgentStatus::Waiting;
    is_running || is_waiting
}

pub struct AgentClock {
    key: Key,
    agent: RunAgent,
}

component!(AgentClock);

#[allow(dead_code)]
impl AgentClock {
    #[track_caller]
    pub fn new(agent: RunAgent) -> Self {
        Self {
            key: Key::here(),
            agent,
        }
    }
}

impl RenderOnce for AgentClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent, .. } = self;

        let has_started = agent.started_at.is_some();
        if !has_started {
            return div().child("Not started").into_any_element();
        }
        LiveDuration::new()
            .look(Look::new().min_w_8())
            .item(agent.timespan())
            .is_running(is_live_agent(&agent))
            .into_any_element()
    }
}
