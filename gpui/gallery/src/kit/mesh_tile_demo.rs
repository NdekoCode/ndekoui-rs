use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

#[derive(Clone)]
struct AgentTile {
    name: &'static str,
    color: fn() -> Hsla,
}

const AGENT_TILES: [AgentTile; 3] = [
    AgentTile {
        name: "Planner",
        color: || theme().series_1,
    },
    AgentTile {
        name: "Researcher",
        color: || theme().series_2,
    },
    AgentTile {
        name: "Writer",
        color: || theme().series_3,
    },
];

const TEAM_TILES: [&str; 4] = ["Growth", "Platform", "Support", "Billing"];

pub struct MeshTileDemo {
    key: Key,
}

component!(MeshTileDemo);
ndekoui_gpui::default_new!(MeshTileDemo);

#[allow(dead_code)]
impl MeshTileDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MeshTileDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3().text_size(px(13.0)))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .children(AGENT_TILES.iter().map(|agent| {
                        div()
                            .id(agent.name)
                            .look(Look::new().flex().items_center().gap_2())
                            .child(MeshTile::new().seed(agent.name).color((agent.color)()))
                            .child(agent.name)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .children(
                        TEAM_TILES.into_iter().map(|team| {
                            MeshTile::new().key(team).seed(team).size(MeshTileSize::Lg)
                        }),
                    ),
            )
    }
}
