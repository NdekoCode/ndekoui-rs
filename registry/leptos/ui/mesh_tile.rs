use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] seed: Signal<String>,
    #[prop(into, optional)] color: MaybeProp<String>,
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

    view! {
        <span
            aria-hidden="true"
            data-slot="mesh-tile"
            data-seed=move || seed.get()
            style=style
            class=classes
        ></span>
    }
}
