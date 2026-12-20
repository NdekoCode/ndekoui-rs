use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::Presence;

use crate::components::ui::kbd::Kbd;

use super::data::{IssueTypeId, StatusId};
use super::task_glyphs::{IssueTypeGem, StatusGlyph};
use super::task_grid::{DRAFT_TITLE_CELL, ID_CELL, PRIORITY_CELL, ROW_CLASS, TASK_GRID};
use super::task_model::status_of;

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-7 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn new_task_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("New task in {name}")
}

/// The row a new task's title is typed in, under the group it goes to.
/// `presence` is the group body's, which opens and closes the row.
#[component]
pub fn DraftRow(
    status: StatusId,
    presence: Presence,
    on_create: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let input_ref = NodeRef::<html::Input>::new();
    let title = RwSignal::new(String::new());
    // Effects run after mount, once the input is in the page.
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    let submit = move || {
        let trimmed = title.with_untracked(|text| text.trim().to_string());
        if trimmed.is_empty() {
            on_cancel.run(());
            return;
        }
        on_create.run(trimmed);
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            submit();
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            on_cancel.run(());
        }
    };
    let handle_blur = move |_: ev::FocusEvent| {
        let is_empty = title.with_untracked(|text| text.trim().is_empty());
        if is_empty {
            on_cancel.run(());
        }
    };
    let change_title = move |event: ev::Event| title.set(event_target_value(&event));
    let row_class = cn(&[TASK_GRID, ROW_CLASS, "bg-primary/[0.04]"]);
    let id_class = cn(&[ID_CELL, "text-muted-foreground text-xs"]);
    let title_class = cn(&["flex min-w-0 items-center gap-2", DRAFT_TITLE_CELL]);
    view! {
        <div role="row" style=move || presence.style() node_ref=presence.node() class=row_class>
            <div role="cell"></div>
            <div role="cell" class=PRIORITY_CELL></div>
            <div role="cell" class=id_class>
                "New"
            </div>
            <div role="cell" class="flex size-7 items-center justify-center">
                <StatusGlyph status=status />
            </div>
            <div role="cell" class=title_class>
                <IssueTypeGem kind=IssueTypeId::Task />
                <input
                    node_ref=input_ref
                    value=""
                    prop:value=move || title.get()
                    on:input=change_title
                    on:keydown=handle_key_down
                    on:blur=handle_blur
                    aria-label=new_task_label_of(status)
                    placeholder="Task title"
                    class=TITLE_INPUT
                />
                <Kbd class="hidden sm:inline-flex">"Enter"</Kbd>
            </div>
        </div>
    }
}
