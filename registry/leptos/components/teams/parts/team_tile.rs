use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::mesh_tile::MeshTile;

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

#[component]
pub fn TeamTile(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] color: Signal<String>,
    #[prop(optional)] size: TileSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[size_class_of(size), &caller_classes])
    };
    let color = Signal::derive(move || Some(color.get()));
    view! { <MeshTile seed=name color=color class=Signal::derive(classes) /> }
}
