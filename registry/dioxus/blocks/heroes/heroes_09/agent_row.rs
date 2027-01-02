use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{AGENTS, AgentId, HERO};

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

#[component]
pub fn AgentRow(lit: AgentId, pressed: Option<AgentId>, on_pick: EventHandler<AgentId>) -> Element {
    let lit_values = vec![agent_id_text(lit).to_string()];
    let change = move |values: Vec<String>| {
        let next = values.first().cloned().unwrap_or_default();
        let next = agent_id_from_text(&next).filter(|next| is_agent_id(*next));
        if let Some(next) = next {
            on_pick.call(next);
        }
    };
    rsx! {
        ToggleGroup {
            aria_label: HERO.agents_label,
            value: lit_values,
            on_value_change: change,
            travel: true,
            indicator_class: LIT_CARD,
            class: "flex w-full flex-wrap justify-center gap-1.5",
            for agent in AGENTS.iter() {
                ToggleGroupItem {
                    key: "{agent_id_text(agent.id)}",
                    value: agent_id_text(agent.id),
                    class: cn(&[AGENT_ITEM, pressed_quiet_of(pressed == Some(agent.id))]),
                    MeshTile {
                        seed: "{agent.role}",
                        color: series_color_of(agent.series),
                        size: MeshTileSize::Lg,
                    }
                    "{agent.role}"
                }
            }
        }
    }
}
