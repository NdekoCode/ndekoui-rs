use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::mesh::{MeshStyle, mesh_in, mesh_of};

const MESH_TILE: &str = "mesh-fill hairline-ring inline-block shrink-0 ring-black/10 ring-inset";

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeshTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl MeshTileSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-4 rounded-[4px]",
            Self::Md => "size-5 rounded-[5px]",
            Self::Lg => "size-7 rounded-md",
        }
    }
}

fn style_of(seed: &str, color: Option<&str>) -> MeshStyle {
    let Some(color) = color else {
        return mesh_of(seed);
    };
    mesh_in(color, seed)
}

#[component]
pub fn MeshTile(
    #[props(into)] seed: String,
    #[props(into)] color: Option<String>,
    #[props(default)] size: MeshTileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let mesh = style_of(&seed, color.as_deref());
    let style = mesh.css();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MESH_TILE, size.class(), &caller_classes]);

    rsx! {
        span {
            "aria-hidden": "true",
            "data-slot": "mesh-tile",
            "data-seed": seed,
            style,
            class: classes,
        }
    }
}
