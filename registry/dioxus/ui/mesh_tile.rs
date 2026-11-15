use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::mesh::{MeshStyle, mesh_in, mesh_of};

const MESH_TILE: &str = "mesh-fill hairline-ring inline-block shrink-0 ring-black/10 ring-inset";

/// The size of a mesh tile, from the height of a line of small text to a
/// list's leading picture.
#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeshTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl MeshTileSize {
    /// The classes of the size: its square and its corners.
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-4 rounded-[4px]",
            Self::Md => "size-5 rounded-[5px]",
            Self::Lg => "size-7 rounded-md",
        }
    }
}

/// The gradient of a tile: in `color` when one is given, in a hue drawn
/// from the seed otherwise.
fn style_of(seed: &str, color: Option<&str>) -> MeshStyle {
    let Some(color) = color else {
        return mesh_of(seed);
    };
    mesh_in(color, seed)
}

/// The picture of an agent, a team or a project that has no logo. Its name
/// always sits beside it, so screen readers skip the tile.
#[component]
pub fn MeshTile(
    /// The name the picture is drawn from. The same name gives the same
    /// picture everywhere.
    #[props(into)]
    seed: String,
    /// A colour that already means something, such as the series colour of
    /// an agent. Without it the hue comes from the seed.
    #[props(into)]
    color: Option<String>,
    #[props(default)] size: MeshTileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let mesh = style_of(&seed, color.as_deref());
    let style = mesh.css();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MESH_TILE, size.class(), &caller_classes]);

    rsx! {
        span { "aria-hidden": "true", style, class: classes }
    }
}
