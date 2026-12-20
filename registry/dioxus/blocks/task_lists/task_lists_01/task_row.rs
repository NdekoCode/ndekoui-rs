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
use super::task_model::{due_label_of, is_overdue, task_key_of, tracker_of};

/// What a row tells the list when its properties change, by task number.
#[derive(Clone, Copy, PartialEq)]
pub struct TaskRowHandlers {
    pub on_status_change: EventHandler<(u32, StatusId)>,
    pub on_priority_change: EventHandler<(u32, PriorityId)>,
    pub on_assignees_change: EventHandler<(u32, Vec<&'static str>)>,
}

fn due_tone_of(task: &Task) -> &'static str {
    if is_overdue(task) {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn row_class_of(is_tracked: bool) -> String {
    if is_tracked {
        return cn(&[TASK_GRID, ROW_CLASS, TRACKED_ROW]);
    }
    cn(&[TASK_GRID, ROW_CLASS])
}

fn title_class_of(status: StatusId) -> String {
    let is_done = status == StatusId::Done;
    if is_done {
        return cn(&["truncate text-[13px]", "text-muted-foreground"]);
    }
    cn(&["truncate text-[13px]"])
}

/// The due date, in red once it has passed.
#[component]
fn DueDate(due: &'static str, task: Task) -> Element {
    let tone = due_tone_of(&task);
    let tone_class = cn(&["text-xs tabular-nums", tone]);
    let is_late = is_overdue(&task);
    let label = due_label_of(due);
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
/// date, each changed in place.
#[component]
pub fn TaskRow(task: Task, presence: PresenceRow, handlers: TaskRowHandlers) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let number = task.number;
    let tracker = tracker_of(&task);
    let is_tracked = tracker.is_some();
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
            class: row_class_of(is_tracked),
            div { role: "cell", class: PRIORITY_CELL,
                PriorityPicker { priority: task.priority, on_change: change_priority }
            }
            div { role: "cell", class: id_class, "{task_key}" }
            div { role: "cell", class: "flex",
                StatusPicker { status: task.status, on_change: change_status }
            }
            div { role: "cell", class: "flex min-w-0 items-center gap-2",
                IssueTypeGem { kind: task.kind }
                span { class: title_class_of(task.status), "{task.title}" }
                if let Some(count) = task.sub_tasks {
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
                if let Some(due) = task.due {
                    DueDate { due, task: task.clone() }
                }
            }
        }
    }
}
