use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{PresenceRow, use_row_presence};
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::data::{PriorityId, StatusId, Task};
use super::motion_parts::height_presence_of;
use super::property_menus::{AssigneePicker, PriorityPicker, StatusPicker};
use super::task_glyphs::{IssueTypeGem, LabelChips, LivePill, SubTaskCountTag};
use super::task_grid::{
    due_cell_look, gutter_cell_look, id_cell_look, labels_cell_look, priority_cell_look, row_look,
    selected_row_look, task_grid_look, tracked_row_look,
};
use super::task_model::{due_label_of, is_overdue, task_key_of, tracker_of};

#[derive(Clone, PartialEq)]
pub struct TaskRowHandlers {
    pub on_status_change: EventHandler<(u32, StatusId)>,
    pub on_priority_change: EventHandler<(u32, PriorityId)>,
    pub on_assignees_change: EventHandler<(u32, Vec<&'static str>)>,
    pub on_select: EventHandler<(u32, bool, bool)>,
}

fn due_tone_of(task: &Task) -> Look {
    if is_overdue(task) {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn selected_look_of(is_selected: bool) -> Look {
    if is_selected {
        return selected_row_look();
    }
    Look::new()
}

fn tracked_look_of(is_tracked: bool) -> Look {
    if is_tracked {
        return tracked_row_look();
    }
    Look::new()
}

fn row_look_of(is_selected: bool, is_tracked: bool) -> Look {
    let selected = selected_look_of(is_selected);
    let tracked = tracked_look_of(is_tracked);
    cn([task_grid_look(), row_look(), selected, tracked])
}

fn title_look_of(status: StatusId) -> Look {
    let is_done = status == StatusId::Done;
    if is_done {
        return cn([
            Look::new().truncate().text_size(px(13.0)),
            Look::new().text_color(theme().muted_foreground),
        ]);
    }
    Look::new().truncate().text_size(px(13.0))
}

struct DueDate {
    key: Key,
    due: &'static str,
    task: Task,
}

component!(DueDate);

impl DueDate {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            due: "",
            task,
        }
    }

    pub fn due(mut self, due: &'static str) -> Self {
        self.due = due;
        self
    }
}

impl RenderOnce for DueDate {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { due, task, .. } = self;

        let tone = due_tone_of(&task);
        let tone_look = cn([Look::new().text_xs().line_height(rems(1.0)).tabular(), tone]);
        let is_late = is_overdue(&task);
        let label = due_label_of(due);
        div().look(tone_look).child(label).when(is_late, |parent| {
            parent.child(div().look(Look::new().sr_only()).child(", overdue"))
        })
    }
}

pub struct TaskRow {
    key: Key,
    task: Task,
    is_selected: bool,
    presence: PresenceRow,
    handlers: TaskRowHandlers,
}

component!(TaskRow);

#[allow(dead_code)]
impl TaskRow {
    #[track_caller]
    pub fn new(task: Task, presence: PresenceRow, handlers: TaskRowHandlers) -> Self {
        Self {
            key: Key::here(),
            task,
            is_selected: false,
            presence,
            handlers,
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }
}

impl RenderOnce for TaskRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            is_selected,
            presence,
            handlers,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let is_range = use_hook(window, cx, || CopyValue::new(false));
        let number = task.number;
        let tracker = tracker_of(&task);
        let is_tracked = tracker.is_some();
        let change_priority = {
            let handlers = handlers.clone();
            let number = number.clone();
            move |picked: PriorityId| {
                handlers.on_priority_change.call((number, picked));
            }
        };
        let change_status = {
            let handlers = handlers.clone();
            let number = number.clone();
            move |picked: StatusId| {
                handlers.on_status_change.call((number, picked));
            }
        };
        let change_assignees = {
            let handlers = handlers.clone();
            let number = number.clone();
            move |picked: Vec<&'static str>| {
                handlers.on_assignees_change.call((number, picked));
            }
        };
        let note_pointer = {
            let is_range = is_range.clone();
            move |event: ClickEvent| {
                let is_shift_held = event.modifiers().shift;
                is_range.set(is_shift_held);
                if is_shift_held {
                    prevent_default();
                }
            }
        };
        let note_key = {
            let is_range = is_range.clone();
            move |event: KeyDownEvent| is_range.set(event.keystroke.modifiers.shift)
        };
        let select = move |checked: bool| {
            let is_range_pick = is_range.cloned();
            handlers.on_select.call((number, checked, is_range_pick));
        };
        let id_look = cn([
            id_cell_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .text_xs()
                .line_height(rems(1.0))
                .tabular(),
        ]);
        let task_key = task_key_of(&task);
        let select_label = format!("Select {task_key}");
        div()
            .look(cn([presence.look(), row_look_of(is_selected, is_tracked)]))
            .role(Role::Row)
            .child(
                html::tag()
                    .look(gutter_cell_look())
                    .role(Role::Cell)
                    .on_mouse_down(note_pointer)
                    .on_key_down(note_key)
                    .child(
                        Checkbox::new()
                            .checked(is_selected)
                            .on_checked_change(select)
                            .aria_label(select_label),
                    ),
            )
            .child(
                div()
                    .look(priority_cell_look())
                    .role(Role::Cell)
                    .child(PriorityPicker::new(task.priority).on_change(change_priority)),
            )
            .child(div().look(id_look).role(Role::Cell).child(task_key))
            .child(
                div()
                    .look(Look::new().flex())
                    .role(Role::Cell)
                    .child(StatusPicker::new(task.status).on_change(change_status)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_2())
                    .role(Role::Cell)
                    .child(IssueTypeGem::new(task.kind))
                    .child(
                        div()
                            .look(title_look_of(task.status))
                            .child(task.title.clone()),
                    )
                    .when_some(task.sub_tasks, |parent, count| {
                        parent.child(SubTaskCountTag::new(count))
                    })
                    .when_some(tracker, |parent, person| {
                        parent.child(LivePill::new().person_name(person.name))
                    }),
            )
            .child(
                div()
                    .look(labels_cell_look())
                    .role(Role::Cell)
                    .child(LabelChips::new(task.label_ids.clone())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .justify_end()
                            .at_container(px(672.0), |look| look.justify_start()),
                    )
                    .role(Role::Cell)
                    .child(
                        AssigneePicker::new(task.assignee_ids.clone()).on_change(change_assignees),
                    ),
            )
            .child(
                div()
                    .look(due_cell_look())
                    .role(Role::Cell)
                    .when_some(task.due, |parent, due| {
                        parent.child(DueDate::new(task.clone()).due(due))
                    }),
            )
            .carried(presence)
    }
}
