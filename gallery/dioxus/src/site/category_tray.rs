use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::tray_style::{TRAY, TRAY_CELL, TRAY_CELL_LINK, even_cell_spans};

#[derive(Clone, PartialEq)]
pub struct CategoryCell {
    pub href: String,
    pub name: String,
    pub count: String,
    pub picture: Element,
}

const ROWS: &str = "grid gap-1.5 sm:grid-cols-2 lg:grid-cols-12";

// NOTE: on two columns, an odd last cell takes the row.
const CELL_PLACE: &str = "min-w-0 sm:max-lg:last:odd:col-span-full";

const CELL_FACE: &str =
    "hover:bg-card/70 dark:hover:bg-foreground/[0.05] flex h-full flex-col transition-colors";

fn cell_view_of(cell: CategoryCell, span: &'static str) -> Element {
    let place = cn(&[CELL_PLACE, span]);
    let face = cn(&[TRAY_CELL, TRAY_CELL_LINK, CELL_FACE]);
    rsx! {
        li { key: "{cell.href}", class: place,
            a { href: "{cell.href}", class: face,
                {cell.picture}
                span { class: "mt-auto flex items-baseline justify-between gap-2 px-3.5 pt-3 pb-3.5",
                    span { class: "text-sm font-medium", "{cell.name}" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{cell.count}" }
                }
            }
        }
    }
}

#[component]
pub fn CategoryTray(cells: Vec<CategoryCell>, cells_per_row: usize) -> Element {
    let spans = even_cell_spans(cells.len(), cells_per_row);
    let cells = cells.into_iter().zip(spans);
    let cells = cells.map(|(cell, span)| cell_view_of(cell, span));
    let classes = cn(&[TRAY, ROWS]);
    rsx! {
        ul { class: classes, {cells} }
    }
}
