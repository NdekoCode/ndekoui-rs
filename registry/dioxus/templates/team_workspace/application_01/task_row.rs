use dioxus::prelude::*;
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::data::{PriorityId, StatusId, Task};
use super::motion_parts::height_presence_of;
use super::property_menus::{AssigneePicker, PriorityPicker, StatusPicker};
use super::task_glyphs::{IssueTypeGem, LabelChips, LivePill, SubTaskCountTag};
use super::task_grid::{
    DUE_CELL, ID_CELL, LABELS_CELL, PRIORITY_CELL, ROW_CLASS, TASK_GRID, TRACKED_ROW,
};
use super::task_model::{due_label_of, is_overdue, sub_task_count_of, task_key_of, tracker_of};

/// What a row tells the list when its properties change or its title is
/// clicked, by task number.
#[derive(Clone, Copy, PartialEq)]
pub struct TaskRowHandlers {
    pub on_status_change: EventHandler<(u32, StatusId)>,
    pub on_priority_change: EventHandler<(u32, PriorityId)>,
    pub on_assignees_change: EventHandler<(u32, Vec<&'static str>)>,
    pub on_open: EventHandler<u32>,
}

const OPEN_ROW: &str = "bg-primary/[0.06] hover:bg-primary/[0.08]";

const TITLE_BUTTON: &str = "focus-visible:ring-ring/25 min-w-0 cursor-pointer truncate rounded-sm text-left text-[13px] outline-none focus-visible:ring-[3px]";

fn due_tone_of(task: &Task) -> &'static str {
    if is_overdue(task) {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn row_class_of(is_tracked: bool, is_open: bool) -> String {
    let tracked = tracked_class_of(is_tracked);
    let open = open_class_of(is_open);
    cn(&[TASK_GRID, ROW_CLASS, tracked, open])
}

fn tracked_class_of(is_tracked: bool) -> &'static str {
    if is_tracked {
        return TRACKED_ROW;
    }
    ""
}

fn open_class_of(is_open: bool) -> &'static str {
    if is_open {
        return OPEN_ROW;
    }
    ""
}

fn title_class_of(status: StatusId) -> String {
    let is_done = status == StatusId::Done;
    if is_done {
        return cn(&[TITLE_BUTTON, "text-muted-foreground"]);
    }
    cn(&[TITLE_BUTTON])
}

/// The due date, in red once it has passed; nothing without one.
#[component]
fn DueDate(task: Task) -> Element {
    let Some(due) = &task.due else {
        return rsx! {};
    };
    let label = due_label_of(due);
    let tone = due_tone_of(&task);
    let tone_class = cn(&["text-xs tabular-nums", tone]);
    let is_late = is_overdue(&task);
    rsx! {
        span { class: tone_class,
            "{label}"
            if is_late {
                span { class: "sr-only", ", overdue" }
            }
        }
    }
}

/// One task: its priority, key, status, title, labels, people and due
/// date, each changed in place. The title opens the task.
#[component]
pub fn TaskRow(
    task: Task,
    is_open: bool,
    presence: PresenceRow,
    handlers: TaskRowHandlers,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let number = task.number;
    let tracker = tracker_of(&task);
    let is_tracked = tracker.is_some();
    let sub_tasks = sub_task_count_of(&task);
    let change_priority = move |picked: PriorityId| {
        handlers.on_priority_change.call((number, picked));
    };
    let change_status = move |picked: StatusId| {
        handlers.on_status_change.call((number, picked));
    };
    let change_assignees = move |picked: Vec<&'static str>| {
        handlers.on_assignees_change.call((number, picked));
    };
    let id_class = cn(&[ID_CELL, "text-muted-foreground text-xs tabular-nums"]);
    let task_key = task_key_of(&task);
    rsx! {
        div {
            role: "row",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            class: row_class_of(is_tracked, is_open),
            div { role: "cell", class: PRIORITY_CELL,
                PriorityPicker { priority: task.priority, on_change: change_priority }
            }
            div { role: "cell", class: id_class, "{task_key}" }
            div { role: "cell", class: "flex",
                StatusPicker { status: task.status, on_change: change_status }
            }
            div { role: "cell", class: "flex min-w-0 items-center gap-2",
                IssueTypeGem { kind: task.kind }
                button {
                    r#type: "button",
                    aria_haspopup: "dialog",
                    onclick: move |_| handlers.on_open.call(number),
                    class: title_class_of(task.status),
                    "{task.title}"
                }
                if let Some(count) = sub_tasks {
                    SubTaskCountTag { count }
                }
                if let Some(person) = tracker {
                    LivePill { person_name: person.name }
                }
            }
            div { role: "cell", class: LABELS_CELL,
                LabelChips { label_ids: task.label_ids.clone() }
            }
            div { role: "cell", class: "flex justify-end @2xl:justify-start",
                AssigneePicker {
                    assignee_ids: task.assignee_ids.clone(),
                    on_change: change_assignees,
                }
            }
            div { role: "cell", class: DUE_CELL,
                DueDate { task: task.clone() }
            }
        }
    }
}
