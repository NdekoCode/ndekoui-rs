//! A cell or a quarter-hour slot of a grid, which plans an event when clicked.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const DROPPABLE_CELL: &str = "data-dragging:bg-primary/[0.06] flex h-full flex-col overflow-hidden px-0.5 py-1 transition-colors duration-150 sm:px-1";

/// A cell or a quarter-hour slot of a grid, which plans an event when clicked.
#[component]
pub fn DroppableCell(
    #[props(default)] class: String,
    #[props(into)] style: Option<String>,
    on_click: EventHandler<()>,
    children: Element,
) -> Element {
    let classes = cn(&[DROPPABLE_CELL, &class]);
    rsx! {
        div { onclick: move |_| on_click.call(()), style, class: classes, {children} }
    }
}
