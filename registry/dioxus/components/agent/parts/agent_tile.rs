#![allow(dead_code, reason = "each item uses only some of the sizes")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::mesh_tile::MeshTile;

/// The size of an agent's picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl AgentTileSize {
    /// The square and the corners of the size.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-5 rounded-[5px]",
            Self::Md => "size-6 rounded-md",
            Self::Lg => "size-8 rounded-lg",
        }
    }
}

/// The picture of an agent: a gradient drawn from its name, in its series
/// colour. Its name always sits beside it.
#[component]
pub fn AgentTile(
    #[props(into)] name: String,
    series: SeriesSlot,
    #[props(default)] size: AgentTileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let color = series_color_of(series);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[size.class(), &caller_classes]);
    rsx! {
        MeshTile { seed: name, color, class: classes }
    }
}
