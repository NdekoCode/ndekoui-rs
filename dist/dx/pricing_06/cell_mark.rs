use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, MinusIcon};

use super::data::Cell;

#[component]
pub fn CellMark(cell: Cell) -> Element {
    match cell {
        Cell::Check => rsx! {
            span { class: "inline-flex",
                CheckIcon { class: "size-4" }
                span { class: "sr-only", "Included" }
            }
        },
        Cell::Dash => rsx! {
            span { class: "text-muted-foreground inline-flex",
                MinusIcon { class: "size-4" }
                span { class: "sr-only", "Not included" }
            }
        },
        Cell::Value(text) => rsx! {
            span { class: "tabular-nums", "{text}" }
        },
    }
}
