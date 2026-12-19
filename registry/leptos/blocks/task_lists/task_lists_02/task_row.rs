use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{PresenceRow, use_row_presence};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::checkbox::Checkbox;

use super::data::{PriorityId, StatusId, Task};
use super::motion_parts::height_presence_of;
use super::property_menus::{AssigneePicker, PriorityPicker, StatusPicker};
use super::task_glyphs::{IssueTypeGem, LabelChips, LivePill, SubTaskCountTag};
use super::task_grid::{
    DUE_CELL, GUTTER_CELL, ID_CELL, LABELS_CELL, PRIORITY_CELL, ROW_CLASS, SELECTED_ROW, TASK_GRID,
    TRACKED_ROW,
};
use super::task_model::{due_label_of, is_overdue, task_key_of, tracker_of};

/// What a row tells the list when its properties change, by task number.
#[derive(Clone, Copy)]
pub struct TaskRowHandlers {
    pub on_status_change: Callback<(u32, StatusId)>,
    pub on_priority_change: Callback<(u32, PriorityId)>,
    pub on_assignees_change: Callback<(u32, Vec<&'static str>)>,
    /// The task's number, whether it is now selected, and whether the
    /// change runs from the last task picked (Shift held).
    pub on_select: Callback<(u32, bool, bool)>,
}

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

fn selected_class_of(is_selected: bool) -> &'static str {
    if is_selected {
        return SELECTED_ROW;
    }
    ""
}

fn tracked_class_of(is_tracked: bool) -> &'static str {
    if is_tracked {
        return TRACKED_ROW;
    }
    ""
}

fn row_class_of(is_selected: bool, is_tracked: bool) -> String {
    let selected = selected_class_of(is_selected);
    let tracked = tracked_class_of(is_tracked);
    cn(&[TASK_GRID, ROW_CLASS, selected, tracked])
}

/// A Shift click on the box would select the page's text up to it.
fn keep_text_unselected(event: &ev::MouseEvent) {
    if event.shift_key() {
        event.prevent_default();
    }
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
fn DueDate(due: &'static str, task: Memo<Task>) -> impl IntoView {
    let tone_class = move || {
        let tone = task.with(due_tone_of);
        cn(&["text-xs tabular-nums", tone])
    };
    let is_late = move || task.with(is_overdue);
    view! {
        <span class=tone_class>
            {due_label_of(due)}
            <Show when=is_late>
                <span class="sr-only">", overdue"</span>
            </Show>
        </span>
    }
}

/// One task: its selection box, priority, key, status, title, labels,
/// people and due date, each changed in place.
#[component]
pub fn TaskRow(
    task: Task,
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(into)] is_selected: Signal<bool>,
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
    let title_class = move || title_class_of(status.get());
    let change_priority = Callback::new(move |picked: PriorityId| {
        handlers.on_priority_change.run((number, picked));
    });
    let change_status = Callback::new(move |picked: StatusId| {
        handlers.on_status_change.run((number, picked));
    });
    let change_assignees = Callback::new(move |picked: Vec<&'static str>| {
        handlers.on_assignees_change.run((number, picked));
    });
    // The box reports only its new state, so the cell notes whether Shift
    // was held when the press began.
    let is_range = StoredValue::new(false);
    let note_pointer = move |event: ev::MouseEvent| {
        is_range.set_value(event.shift_key());
        keep_text_unselected(&event);
    };
    let note_key = move |event: ev::KeyboardEvent| is_range.set_value(event.shift_key());
    let select = Callback::new(move |checked: bool| {
        let is_range_pick = is_range.get_value();
        handlers.on_select.run((number, checked, is_range_pick));
    });
    let row_class = move || row_class_of(is_selected.get(), is_tracked);
    let select_label = format!("Select {}", task_key_of(&task));
    let id_class = cn(&[ID_CELL, "text-muted-foreground text-xs tabular-nums"]);
    view! {
        <div
            role="row"
            style=move || presence.style()
            node_ref=presence.node()
            class=row_class
        >
            <div role="cell" class=GUTTER_CELL on:mousedown=note_pointer on:keydown=note_key>
                <Checkbox
                    checked=is_selected
                    on_checked_change=select
                    attr:aria-label=select_label
                />
            </div>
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
                <span class=title_class>{task.title.clone()}</span>
                {task.sub_tasks.map(|count| view! { <SubTaskCountTag count=count /> })}
                {tracker.map(|person| view! { <LivePill person_name=person.name /> })}
            </div>
            <div role="cell" class=LABELS_CELL>
                <LabelChips label_ids=task.label_ids.clone() />
            </div>
            <div role="cell" class="flex justify-end @2xl:justify-start">
                <AssigneePicker assignee_ids=assignee_ids on_change=change_assignees />
            </div>
            <div role="cell" class=DUE_CELL>
                {task.due.map(|due| view! { <DueDate due=due task=current /> })}
            </div>
        </div>
    }
}
