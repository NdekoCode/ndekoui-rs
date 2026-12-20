use leptos::prelude::*;
use ndekoui_leptos::motion::{PresenceRow, use_row_presence};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
#[derive(Clone, Copy)]
pub struct TaskRowHandlers {
    pub on_status_change: Callback<(u32, StatusId)>,
    pub on_priority_change: Callback<(u32, PriorityId)>,
    pub on_assignees_change: Callback<(u32, Vec<&'static str>)>,
    pub on_open: Callback<u32>,
}

const OPEN_ROW: &str = "bg-primary/[0.06] hover:bg-primary/[0.08]";

const TITLE_BUTTON: &str = "focus-visible:ring-ring/25 min-w-0 cursor-pointer truncate rounded-sm text-left text-[13px] outline-none focus-visible:ring-[3px]";

fn task_in(tasks: &[Task], number: u32) -> Option<Task> {
    let mut candidates = tasks.iter();
    let found = candidates.find(|task| task.number == number);
    found.cloned()
}

/// The row's task as the list has it now, or as it last was once the list
/// drops it and the row leaves.
fn use_live_task(tasks: Signal<Vec<Task>>, task: &Task) -> Memo<Task> {
    let first = task.clone();
    Memo::new(move |previous: Option<&Task>| {
        let found = tasks.with(|all| task_in(all, first.number));
        let kept = previous.unwrap_or(&first).clone();
        found.unwrap_or(kept)
    })
}

fn due_tone_of(task: &Task) -> &'static str {
    if is_overdue(task) {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn due_text_of(task: &Task) -> String {
    let Some(due) = &task.due else {
        return String::new();
    };
    due_label_of(due)
}

fn has_due(task: &Task) -> bool {
    task.due.is_some()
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

/// The due date, in red once it has passed.
#[component]
fn DueDate(task: Memo<Task>) -> impl IntoView {
    let tone_class = move || {
        let tone = task.with(due_tone_of);
        cn(&["text-xs tabular-nums", tone])
    };
    let is_late = move || task.with(is_overdue);
    let due_text = move || task.with(due_text_of);
    view! {
        <span class=tone_class>
            {due_text}
            <Show when=is_late>
                <span class="sr-only">", overdue"</span>
            </Show>
        </span>
    }
}

/// One task: its priority, key, status, title, labels, people and due
/// date, each changed in place. The title opens the task.
#[component]
pub fn TaskRow(
    task: Task,
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(into)] is_open: Signal<bool>,
    presence: PresenceRow,
    handlers: TaskRowHandlers,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let current = use_live_task(tasks, &task);
    let number = task.number;
    let tracker = tracker_of(&task);
    let is_tracked = tracker.is_some();
    let status = Signal::derive(move || current.with(|shown| shown.status));
    let priority = Signal::derive(move || current.with(|shown| shown.priority));
    let assignee_ids = Signal::derive(move || current.with(|shown| shown.assignee_ids.clone()));
    let title = move || current.with(|shown| shown.title.clone());
    let title_class = move || title_class_of(status.get());
    let row_class = move || row_class_of(is_tracked, is_open.get());
    let sub_tasks = move || {
        let count = current.with(sub_task_count_of);
        count.map(|count| view! { <SubTaskCountTag count=count /> })
    };
    let labels = move || {
        let label_ids = current.with(|shown| shown.label_ids.clone());
        view! { <LabelChips label_ids=label_ids /> }
    };
    let shows_due = move || current.with(has_due);
    let change_priority = Callback::new(move |picked: PriorityId| {
        handlers.on_priority_change.run((number, picked));
    });
    let change_status = Callback::new(move |picked: StatusId| {
        handlers.on_status_change.run((number, picked));
    });
    let change_assignees = Callback::new(move |picked: Vec<&'static str>| {
        handlers.on_assignees_change.run((number, picked));
    });
    let open = move |_| handlers.on_open.run(number);
    let id_class = cn(&[ID_CELL, "text-muted-foreground text-xs tabular-nums"]);
    view! {
        <div
            role="row"
            style=move || presence.style()
            node_ref=presence.node()
            class=row_class
        >
            <div role="cell" class=PRIORITY_CELL>
                <PriorityPicker priority=priority on_change=change_priority />
            </div>
            <div role="cell" class=id_class>
                {task_key_of(&task)}
            </div>
            <div role="cell" class="flex">
                <StatusPicker status=status on_change=change_status />
            </div>
            <div role="cell" class="flex min-w-0 items-center gap-2">
                <IssueTypeGem kind=task.kind />
                <button type="button" aria-haspopup="dialog" on:click=open class=title_class>
                    {title}
                </button>
                {sub_tasks}
                {tracker.map(|person| view! { <LivePill person_name=person.name /> })}
            </div>
            <div role="cell" class=LABELS_CELL>
                {labels}
            </div>
            <div role="cell" class="flex justify-end @2xl:justify-start">
                <AssigneePicker assignee_ids=assignee_ids on_change=change_assignees />
            </div>
            <div role="cell" class=DUE_CELL>
                <Show when=shows_due>
                    <DueDate task=current />
                </Show>
            </div>
        </div>
    }
}
