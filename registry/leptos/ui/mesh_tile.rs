use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)]
    seed: Signal<String>,
    /// A colour that already means something, such as the series colour of
    /// an agent. Without it the hue comes from the seed.
    #[prop(into, optional)]
    color: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<MeshTileSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let style = move || {
        let chosen_seed = seed.get();
        let chosen_color = color.get();
        let mesh = style_of(&chosen_seed, chosen_color.as_deref());
        mesh.css()
    };
    let classes = move || {
        let chosen_size = size.get();
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[MESH_TILE, chosen_size.class(), &caller_classes])
    };

    view! { <span aria-hidden="true" style=style class=classes></span> }
}
