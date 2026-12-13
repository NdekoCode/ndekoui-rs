//! The tile of a team without a logo.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::mesh_tile::MeshTile;

/// The size of a team tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

fn size_class_of(size: TileSize) -> &'static str {
    match size {
        TileSize::Sm => "size-5 rounded-[5px]",
        TileSize::Md => "size-6 rounded-md",
        TileSize::Lg => "size-9 rounded-lg",
    }
}

/// A team without a logo: a picture drawn from its name, in its colour.
#[component]
pub fn TeamTile(
    #[props(into)] name: String,
    #[props(into)] color: String,
    #[props(default)] size: TileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[size_class_of(size), &caller_classes]);
    rsx! {
        MeshTile { seed: name, color, class: classes }
    }
}
