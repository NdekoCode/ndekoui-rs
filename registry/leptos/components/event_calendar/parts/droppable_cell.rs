//! A cell or a quarter-hour slot of a grid, which plans an event when clicked.

use leptos::prelude::*;
use ndekoui_leptos::cn;

const DROPPABLE_CELL: &str = "data-dragging:bg-primary/[0.06] flex h-full flex-col overflow-hidden px-0.5 py-1 transition-colors duration-150 sm:px-1";

/// A cell or a quarter-hour slot of a grid, which plans an event when clicked.
#[component]
pub fn DroppableCell(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: Option<String>,
    #[prop(into)] on_click: Callback<()>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = cn(&[DROPPABLE_CELL, &class]);
    view! {
        <div on:click=move |_| on_click.run(()) style=style class=classes>
            {children.map(|children| children())}
        </div>
    }
}
