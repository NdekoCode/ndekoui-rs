use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, MinusIcon};

use super::data::Cell;

/// A check for included, a dash for not included, or the value itself; a
/// screen reader hears the words.
#[component]
pub fn CellMark(cell: Cell) -> impl IntoView {
    match cell {
        Cell::Check => view! {
            <span class="inline-flex">
                <CheckIcon class="size-4" />
                <span class="sr-only">"Included"</span>
            </span>
        }
        .into_any(),
        Cell::Dash => view! {
            <span class="text-muted-foreground inline-flex">
                <MinusIcon class="size-4" />
                <span class="sr-only">"Not included"</span>
            </span>
        }
        .into_any(),
        Cell::Value(text) => view! { <span class="tabular-nums">{text}</span> }.into_any(),
    }
}
