use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{AGENTS, Agent, AgentId, HERO};

const LIT_CARD: &str = "bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.06]";

const AGENT_ITEM: &str = "bg-foreground/[0.04] h-9 rounded-full ps-1 pe-3";

fn is_agent_id(value: AgentId) -> bool {
    AGENTS.iter().any(|agent| agent.id == value)
}

fn agent_id_text(agent_id: AgentId) -> &'static str {
    match agent_id {
        AgentId::Planner => "planner",
        AgentId::Researcher => "researcher",
        AgentId::Writer => "writer",
        AgentId::Reviewer => "reviewer",
        AgentId::Coder => "coder",
    }
}

fn agent_id_from_text(text: &str) -> Option<AgentId> {
    match text {
        "planner" => Some(AgentId::Planner),
        "researcher" => Some(AgentId::Researcher),
        "writer" => Some(AgentId::Writer),
        "reviewer" => Some(AgentId::Reviewer),
        "coder" => Some(AgentId::Coder),
        _ => None,
    }
}

fn agent_of(agent: &'static Agent, pressed: Signal<Option<AgentId>>) -> impl IntoView + use<> {
    let value = agent_id_text(agent.id);
    let class = Signal::derive(move || {
        cn(&[
            AGENT_ITEM,
            pressed_quiet_of(pressed.get() == Some(agent.id)),
        ])
    });
    let seed = agent.role;
    let color = series_color_of(agent.series);
    let text = agent.role;
    view! {
        <ToggleGroupItem value=value class=class>
            <MeshTile seed=seed color=color size=MeshTileSize::Lg />
            {text}
        </ToggleGroupItem>
    }
}

#[component]
pub fn AgentRow(
    lit: Signal<AgentId>,
    pressed: Signal<Option<AgentId>>,
    #[prop(into)] on_pick: Callback<AgentId>,
) -> impl IntoView {
    let lit_values = move || vec![agent_id_text(lit.get()).to_string()];
    let agents = {
        move || {
            let agents = AGENTS.iter().map(|entry| agent_of(entry, pressed));
            agents.collect_view()
        }
    };
    let aria_label = HERO.agents_label;
    let value = Signal::derive(lit_values);
    let change = move |values: Vec<String>| {
        let next = values.first().cloned().unwrap_or_default();
        let next = agent_id_from_text(&next).filter(|next| is_agent_id(*next));
        if let Some(next) = next {
            on_pick.run(next);
        }
    };
    view! {
        <ToggleGroup
            attr:aria-label=aria_label
            value=value
            on_value_change=change
            travel=true
            indicator_class=LIT_CARD
            class="flex w-full flex-wrap justify-center gap-1.5"
        >
            {agents}
        </ToggleGroup>
    }
}
