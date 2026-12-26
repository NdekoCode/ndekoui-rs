use leptos::prelude::*;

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

fn agent_row_of(agent: &AgentTile) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2">
            <MeshTile seed=agent.name color=agent.color />
            {agent.name}
        </li>
    }
}

fn team_tile_of(team: &&'static str) -> impl IntoView {
    let team = *team;
    view! { <MeshTile seed=team size=MeshTileSize::Lg /> }
}

#[component]
pub fn MeshTileDemo() -> impl IntoView {
    let agents = AGENT_TILES.iter().map(agent_row_of);
    let agents = agents.collect_view();
    let teams = TEAM_TILES.iter().map(team_tile_of);
    let teams = teams.collect_view();

    view! {
        <div class="flex flex-col gap-3 text-[13px]">
            <ul class="flex flex-col gap-2">{agents}</ul>
            <div class="flex items-center gap-1.5">{teams}</div>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <MeshTileDemo /> }.into_any()
}
