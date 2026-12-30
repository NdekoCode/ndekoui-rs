use dioxus::prelude::*;

use super::category_tray::{CategoryCell, CategoryTray};
use super::scaled_frame::ScaledFrame;

const CELLS_PER_ROW: usize = 3;

#[derive(Clone, PartialEq, Eq)]
pub struct BundleTile {
    pub href: String,
    pub preview_src: String,
    pub name: &'static str,
    pub count: String,
}

fn cell_of(tile: BundleTile) -> CategoryCell {
    let preview_title = format!("{} preview", tile.name);
    let picture = rsx! {
        span { class: "block p-1.5 pb-0",
            ScaledFrame { src: tile.preview_src, title: preview_title }
        }
    };
    CategoryCell {
        href: tile.href,
        name: tile.name.to_string(),
        count: tile.count,
        picture,
    }
}

#[component]
pub fn BundleTileGrid(tiles: Vec<BundleTile>) -> Element {
    let cells: Vec<CategoryCell> = tiles.into_iter().map(cell_of).collect();
    rsx! {
        CategoryTray { cells, cells_per_row: CELLS_PER_ROW }
    }
}
