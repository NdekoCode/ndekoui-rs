use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

/// The open group's rows: the draft row, then the tasks. They start at
/// rest each time the group unfolds, as React's inner `AnimatePresence`
/// with `initial={false}` mounts anew.
#[component]
fn GroupBody(
    status: StatusId,
    tasks: Vec<Task>,
    selected_ids: Vec<u32>,
    is_drafting: bool,
    on_create: EventHandler<String>,
    on_cancel_draft: EventHandler<()>,
    handlers: TaskRowHandlers,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = height_presence_of(should_reduce_motion());
    let list = use_presence_list(&tasks, task_number_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        DraftRow {
            status,
            is_drafting,
            motion: row_motion,
            on_create,
            on_cancel: on_cancel_draft,
        }
        for row in rows {
            TaskRow {
                key: "{row.key}",
                task: row.item,
                is_selected: selected_ids.contains(&row.key),
                presence: row.presence,
                handlers,
            }
        }
    }
}

/// One status of the list: its band, which folds the group and adds a
/// task to it, and its rows.
#[component]
pub fn TaskGroup(
    status: StatusId,
    presence: PresenceRow,
    tasks: Vec<Task>,
    selected_ids: Vec<u32>,
    is_collapsed: bool,
    is_drafting: bool,
    on_toggle_collapsed: EventHandler<StatusId>,
    on_start_draft: EventHandler<StatusId>,
    on_create: EventHandler<(StatusId, String)>,
    on_cancel_draft: EventHandler<()>,
    handlers: TaskRowHandlers,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let body_motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, fade_presence());
    let meta = status_of(status);
    let is_open = !is_collapsed;
    let body = use_presence(is_open, body_motion);
    let count = tasks.len();
    let count_value = count as f64;
    let count_text = count_label(count, "task", "tasks");
    let fold_label = fold_label_of(meta.name, is_collapsed);
    let band_class = cn(&[TASK_GRID, BAND_FILL, "sticky top-9 z-10 h-9"]);
    let add_label = format!("Add a task to {}", meta.name);
    let create = move |title: String| on_create.call((status, title));
    rsx! {
        section {
            role: "rowgroup",
            aria_label: meta.name,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { role: "row", class: band_class,
                div {
                    role: "cell",
                    class: "col-[1/-2] flex min-w-0 items-center gap-2",
                    button {
                        r#type: "button",
                        aria_expanded: "{is_open}",
                        aria_label: fold_label,
                        onclick: move |_| on_toggle_collapsed.call(status),
                        class: FOLD_BUTTON,
                        ChevronDownIcon { class: chevron_class_of(is_collapsed) }
                    }
                    StatusGlyph { status }
                    span { class: "truncate text-[13px] font-medium", "{meta.name}" }
                    span { class: COUNT_CHIP,
                        span { aria_hidden: "true",
                            MotionNumber { value: count_value }
                        }
                        span { class: "sr-only", "{count_text}" }
                    }
                }
                div { role: "cell", class: "flex justify-end",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: add_label,
                        onclick: move |_| on_start_draft.call(status),
                        class: "text-muted-foreground",
                        PlusIcon {}
                    }
                }
            }
            if body.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: body.style(),
                    "data-ndekoui-presence": body.mark(),
                    onmounted: move |event| body.on_mounted(event),
                    GroupBody {
                        status,
                        tasks,
                        selected_ids,
                        is_drafting,
                        on_create: create,
                        on_cancel_draft,
                        handlers,
                    }
                }
            }
        }
    }
}
