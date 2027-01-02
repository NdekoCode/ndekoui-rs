use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::mesh_tile::MeshTile;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl AgentTileSize {
    pub fn look(self) -> Look {
        match self {
            Self::Sm => Look::new().size_5().rounded(px(5.0)),
            Self::Md => Look::new().size_6().rounded(theme().radius_md),
            Self::Lg => Look::new().size_8().rounded(theme().radius_lg),
        }
    }
}

pub struct AgentTile {
    key: Key,
    name: String,
    series: SeriesSlot,
    size: AgentTileSize,
    look: Option<Look>,
}

component!(AgentTile);

#[allow(dead_code)]
impl AgentTile {
    #[track_caller]
    pub fn new(series: SeriesSlot) -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            series,
            size: Default::default(),
            look: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn size(mut self, size: AgentTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            series,
            size,
            look,
            ..
        } = self;

        let color = series_color_of(series);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([size.look(), caller_looks]);
        MeshTile::new().look(looks).seed(name).color(color)
    }
}
