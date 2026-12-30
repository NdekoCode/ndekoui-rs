use leptos::prelude::*;

use super::category_tray::{CategoryCell, CategoryTray};
use super::scaled_frame::ScaledFrame;

const CELLS_PER_ROW: usize = 3;

pub struct BundleTile {
    pub href: String,
    pub preview_src: String,
    pub name: &'static str,
    pub count: String,
}

fn cell_of(tile: BundleTile) -> CategoryCell {
    let preview_title = format!("{} preview", tile.name);
    let picture = view! {
        <span class="block p-1.5 pb-0">
            <ScaledFrame src=tile.preview_src title=preview_title />
        </span>
    };
    CategoryCell {
        href: tile.href,
        name: tile.name.to_string(),
        count: tile.count,
        picture: picture.into_any(),
    }
}

#[component]
pub fn BundleTileGrid(tiles: Vec<BundleTile>) -> impl IntoView {
    let cells = tiles.into_iter().map(cell_of).collect();
    view! { <CategoryTray cells cells_per_row=CELLS_PER_ROW /> }
}
