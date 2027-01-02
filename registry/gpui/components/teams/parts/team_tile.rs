use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

use crate::components::ui::mesh_tile::MeshTile;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

fn size_look_of(size: TileSize) -> Look {
    match size {
        TileSize::Sm => Look::new().size_5().rounded(px(5.0)),
        TileSize::Md => Look::new().size_6().rounded(theme().radius_md),
        TileSize::Lg => Look::new().size_9().rounded(theme().radius_lg),
    }
}

pub struct TeamTile {
    key: Key,
    name: String,
    color: String,
    size: TileSize,
    look: Option<Look>,
}

component!(TeamTile);
ndekoui_gpui::default_new!(TeamTile);

#[allow(dead_code)]
impl TeamTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            color: String::new(),
            size: Default::default(),
            look: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }

    pub fn size(mut self, size: TileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TeamTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            color,
            size,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([size_look_of(size), caller_looks]);
        MeshTile::new()
            .look(looks)
            .seed(name)
            .color(css_color(&color))
    }
}
