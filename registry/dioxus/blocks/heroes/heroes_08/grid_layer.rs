use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{CELLS, GridCell, LIT_COUNT, ORDER};

const GRID_STYLE: &str = "background-image:linear-gradient(to right, var(--border) var(--hairline), transparent var(--hairline)), linear-gradient(to bottom, var(--border) var(--hairline), transparent var(--hairline));background-size:var(--cell) var(--cell)";

const BOARD_STYLE: &str = "width:calc(var(--cell) * 21)";

const LINES_FADE: &str =
    "[mask-image:radial-gradient(ellipse_70%_80%_at_50%_45%,black_40%,transparent_100%)]";

fn cell_style_of(cell: &'static GridCell) -> String {
    let style = format!("--column:{};--row:{}", cell.column, cell.row);
    style
}

fn is_lit_at(step: i32, cell_index: i32) -> bool {
    let rank = ORDER
        .iter()
        .position(|&candidate| candidate as i32 == cell_index)
        .map_or(-1, |index| index as i32);
    let count = ORDER.len();
    let shifted = rank - step + count as i32;
    let distance = shifted % count as i32;
    distance < LIT_COUNT
}

fn lit_of(is_lit: bool) -> Option<&'static str> {
    if is_lit {
        return Some("");
    }
    None
}

#[component]
pub fn GridLayer(step: i32) -> Element {
    let class = cn(&["absolute inset-0", LINES_FADE]);
    rsx! {
        div {
            aria_hidden: "true",
            class: "pointer-events-none absolute inset-0 overflow-hidden [--cell:4.5rem]",
            div {
                style: BOARD_STYLE,
                class: "absolute inset-y-0 left-1/2 -translate-x-1/2",
                div { style: GRID_STYLE, class }
                {
                    (0..)
                        .zip(CELLS.iter())
                        .map(|(index, cell)| {
                            let is_lit = is_lit_at(step, index);
                            rsx! {
                                span {
                                    key: "{cell.name}",
                                    style: cell_style_of(cell),
                                    "data-lit": lit_of(is_lit),
                                    class: "absolute top-[calc(var(--cell)*var(--row))] left-[calc(var(--cell)*var(--column))] flex size-(--cell) scale-90 items-center justify-center opacity-0 transition-[opacity,scale] duration-300 ease-(--ease-out-strong) data-lit:scale-100 data-lit:opacity-100 data-lit:duration-500 motion-reduce:transition-none",
                                    BrandTile { brand: cell.brand, size: BrandTileSize::Xxl }
                                }
                            }
                        })
                }
            }
        }
    }
}
