use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, PlusIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{StatusId, Task};
use super::draft_row::DraftRow;
use super::motion_parts::{fade_presence, height_presence_of};
use super::task_glyphs::StatusGlyph;
use super::task_grid::{BAND_FILL, COUNT_CHIP, TASK_GRID};
use super::task_model::{count_label, status_of};
use super::task_row::{TaskRow, TaskRowHandlers};

const FOLD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 -ml-1 inline-flex size-6 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

fn fold_label_of(name: &str, is_collapsed: bool) -> String {
    if is_collapsed {
        return format!("Show {name}");
    }
    format!("Fold {name}")
}

fn chevron_class_of(is_collapsed: bool) -> String {
    if is_collapsed {
        return cn(&[CHEVRON, "-rotate-90"]);
    }
    cn(&[CHEVRON])
}

fn task_number_of(task: &Task) -> u32 {
    task.number
}

fn is_selected_of(selected_ids: Signal<Vec<u32>>, number: u32) -> Signal<bool> {
    Signal::derive(move || selected_ids.with(|ids| ids.contains(&number)))
}

/// The open group's rows: the draft row, then the tasks. They start at
/// rest each time the group unfolds, as React's inner `AnimatePresence`
/// with `initial={false}` mounts anew.
#[component]
fn GroupBody(
    status: StatusId,
    tasks: Signal<Vec<Task>>,
    selected_ids: Signal<Vec<u32>>,
    is_drafting: Signal<bool>,
    on_create: Callback<String>,
    on_cancel_draft: Callback<()>,
    handlers: TaskRowHandlers,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let draft = use_presence(is_drafting, row_motion);
    let rows = use_presence_list(tasks, task_number_of, PresenceMode::Sync);
    view! {
        <Show when=move || draft.is_mounted()>
            <DraftRow status=status presence=draft on_create=on_create on_cancel=on_cancel_draft />
        </Show>
        <For each=move || rows.rows() key=|row| row.key let:row>
            <TaskRow
                task=row.item
                tasks=tasks
                is_selected=is_selected_of(selected_ids, row.key)
                presence=row.presence
                handlers=handlers
            />
        </For>
    }
}

/// One status of the list: its band, which folds the group and adds a
/// task to it, and its rows.
#[component]
pub fn TaskGroup(
    status: StatusId,
    presence: PresenceRow,
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(into)] selected_ids: Signal<Vec<u32>>,
    #[prop(into)] is_collapsed: Signal<bool>,
    #[prop(into)] is_drafting: Signal<bool>,
    on_toggle_collapsed: Callback<StatusId>,
    on_start_draft: Callback<StatusId>,
    on_create: Callback<(StatusId, String)>,
    on_cancel_draft: Callback<()>,
    handlers: TaskRowHandlers,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let body_motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, fade_presence());
    let meta = status_of(status);
    let is_open = Signal::derive(move || !is_collapsed.get());
    let body = use_presence(is_open, body_motion);
    let count = Signal::derive(move || tasks.with(Vec::len));
    let count_value = Signal::derive(move || count.get() as f64);
    let count_text = move || count_label(count.get(), "task", "tasks");
    let fold_label = move || fold_label_of(meta.name, is_collapsed.get());
    let chevron_class = Signal::derive(move || chevron_class_of(is_collapsed.get()));
    let expanded = move || is_open.get().to_string();
    let create = Callback::new(move |title: String| on_create.run((status, title)));
    let band_class = cn(&[TASK_GRID, BAND_FILL, "sticky top-9 z-10 h-9"]);
    let add_label = format!("Add a task to {}", meta.name);
    view! {
        <section
            role="rowgroup"
            aria-label=meta.name
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div role="row" class=band_class>
                <div role="cell" class="col-[1/-2] flex min-w-0 items-center gap-2">
                    <button
                        type="button"
                        aria-expanded=expanded
                        aria-label=fold_label
                        on:click=move |_| on_toggle_collapsed.run(status)
                        class=FOLD_BUTTON
                    >
                        <ChevronDownIcon class=chevron_class />
                    </button>
                    <StatusGlyph status=status />
                    <span class="truncate text-[13px] font-medium">{meta.name}</span>
                    <span class=COUNT_CHIP>
                        <span aria-hidden="true">
                            <MotionNumber value=count_value />
                        </span>
                        <span class="sr-only">{count_text}</span>
                    </span>
                </div>
                <div role="cell" class="flex justify-end">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=add_label
                        on_click=move |_| on_start_draft.run(status)
                        class="text-muted-foreground"
                    >
                        <PlusIcon />
                    </Button>
                </div>
            </div>
            <Show when=move || body.is_mounted()>
                <div class="overflow-hidden" style=move || body.style() node_ref=body.node()>
                    <GroupBody
                        status=status
                        tasks=tasks
                        selected_ids=selected_ids
                        is_drafting=is_drafting
                        on_create=create
                        on_cancel_draft=on_cancel_draft
                        handlers=handlers
                    />
                </div>
            </Show>
        </section>
    }
}
