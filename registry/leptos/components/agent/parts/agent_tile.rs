#![allow(dead_code, reason = "each item uses only some of the sizes")]

use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] name: String,
    series: SeriesSlot,
    #[prop(optional)] size: AgentTileSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let color = series_color_of(series);
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[size.class(), &caller_classes])
    });
    view! { <MeshTile seed=name color=color class=classes /> }
}
