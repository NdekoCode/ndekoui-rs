//! The mesh tile demo, as `app/kit/_demos/data-display-demos.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;

use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

/// An agent of the demo, with the series colour that already stands for it.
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

/// One agent and its name, its tile in the agent's colour.
fn agent_row_of(agent: &AgentTile) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2">
            <MeshTile seed=agent.name color=agent.color />
            {agent.name}
        </li>
    }
}

/// One team's tile, its hue drawn from its name.
fn team_tile_of(team: &&'static str) -> impl IntoView {
    let team = *team;
    view! { <MeshTile seed=team size=MeshTileSize::Lg /> }
}

/// Three agents in their colours, then four teams in hues drawn from their
/// names.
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

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <MeshTileDemo /> }.into_any()
}
