use ndekoui_gpui::prelude::*;

use crate::components::lib::mesh::{MeshStyle, mesh_in, mesh_of};

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeshTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl MeshTileSize {
    pub fn look(self) -> Look {
        match self {
            Self::Sm => Look::new().size_4().rounded(px(4.0)),
            Self::Md => Look::new().size_5().rounded(px(5.0)),
            Self::Lg => Look::new().size_7().rounded(theme().radius_md),
        }
    }
}

fn mesh_tile() -> Look {
    let edge = black().opacity(0.1);
    Look::new()
        .flex_shrink_0()
        .ring(theme().hairline, edge)
        .ring_inset()
}

fn mesh_style_of(seed: &str, color: Option<Hsla>) -> MeshStyle {
    let Some(color) = color else {
        return mesh_of(seed);
    };
    mesh_in(color, seed)
}

pub struct MeshTile {
    key: Key,
    seed: SharedString,
    color: Option<Hsla>,
    size: MeshTileSize,
    look: Look,
}

component!(MeshTile);
ndekoui_gpui::default_new!(MeshTile);

impl MeshTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            seed: SharedString::default(),
            color: None,
            size: MeshTileSize::default(),
            look: Look::new(),
        }
    }

    pub fn seed(mut self, seed: impl Into<SharedString>) -> Self {
        self.seed = seed.into();
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn size(mut self, size: MeshTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MeshTile {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mesh = mesh_style_of(&self.seed, self.color);
        let look = cn([mesh_tile(), mesh.look(), self.size.look(), self.look]);
        div().look(look)
    }
}
