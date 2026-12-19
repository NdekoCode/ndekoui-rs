use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::checkbox::Checkbox;

use super::task_grid::{DUE_CELL, GUTTER_CELL, ID_CELL, LABELS_CELL, PRIORITY_CELL, TASK_GRID};

const LABEL_CELL: &str = "text-xs font-medium text-muted-foreground";

/// How much of the shown tasks is selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionState {
    None,
    Some,
    All,
}

/// The sticky row that names the table's columns.
#[component]
pub fn ColumnLabels(
    #[prop(into)] selection: Signal<SelectionState>,
    on_toggle_all: Callback<bool>,
) -> impl IntoView {
    let is_all_selected = Signal::derive(move || selection.get() == SelectionState::All);
    let is_partly_selected = Signal::derive(move || selection.get() == SelectionState::Some);
    let row_class = cn(&[
        TASK_GRID,
        "bg-background hairline-b border-border sticky top-0 z-20 h-9",
    ]);
    let id_class = cn(&[ID_CELL, LABEL_CELL]);
    let labels_class = cn(&[LABELS_CELL, LABEL_CELL]);
    let people_class = cn(&[LABEL_CELL, "text-right @2xl:text-left"]);
    let due_class = cn(&[DUE_CELL, LABEL_CELL]);
    view! {
        <div role="row" class=row_class>
            <div role="columnheader" class=GUTTER_CELL>
                <Checkbox
                    checked=is_all_selected
                    indeterminate=is_partly_selected
                    on_checked_change=on_toggle_all
                    attr:aria-label="Select every task shown"
                />
            </div>
            <div role="columnheader" class=PRIORITY_CELL>
                <span class="sr-only">"Priority"</span>
            </div>
            <div role="columnheader" class=id_class>
                "ID"
            </div>
            <div role="columnheader">
                <span class="sr-only">"Status"</span>
            </div>
            <div role="columnheader" class=LABEL_CELL>
                "Title"
            </div>
            <div role="columnheader" class=labels_class>
                "Labels"
            </div>
            <div role="columnheader" class=people_class>
                "People"
            </div>
            <div role="columnheader" class=due_class>
                "Due"
            </div>
        </div>
    }
}
