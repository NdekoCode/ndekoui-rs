use dioxus::prelude::*;

use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

struct AgentTile {
    name: &'static str,
    color: &'static str,
}

const AGENT_TILES: [AgentTile; 3] = [
    AgentTile {
        name: "Planner",
        color: "var(--series-1)",
    },
    AgentTile {
        name: "Researcher",
        color: "var(--series-2)",
    },
    AgentTile {
        name: "Writer",
        color: "var(--series-3)",
    },
];

const TEAM_TILES: [&str; 4] = ["Growth", "Platform", "Support", "Billing"];

#[component]
pub fn MeshTileDemo() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3 text-[13px]",
            ul { class: "flex flex-col gap-2",
                for agent in AGENT_TILES.iter() {
                    li { key: "{agent.name}", class: "flex items-center gap-2",
                        MeshTile { seed: agent.name, color: agent.color }
                        {agent.name}
                    }
                }
            }
            div { class: "flex items-center gap-1.5",
                for team in TEAM_TILES {
                    MeshTile { key: "{team}", seed: team, size: MeshTileSize::Lg }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        MeshTileDemo {}
    }
}
