use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{PresenceRow, use_row_presence};
use ndekoui_gpui::prelude::*;

use super::data::{PriorityId, StatusId, Task};
use super::motion_parts::height_presence_of;
use super::property_menus::{AssigneePicker, PriorityPicker, StatusPicker};
use super::task_glyphs::{IssueTypeGem, LabelChips, LivePill, SubTaskCountTag};
use super::task_grid::{
    due_cell_look, id_cell_look, labels_cell_look, priority_cell_look, row_look, task_grid_look,
    tracked_row_look,
};
use super::task_model::{due_label_of, is_overdue, sub_task_count_of, task_key_of, tracker_of};

#[derive(Clone, PartialEq)]
pub struct TaskRowHandlers {
    pub on_status_change: EventHandler<(u32, StatusId)>,
    pub on_priority_change: EventHandler<(u32, PriorityId)>,
    pub on_assignees_change: EventHandler<(u32, Vec<&'static str>)>,
    pub on_open: EventHandler<u32>,
}

fn open_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.06))
        .hover(|look| look.bg(theme().primary.opacity(0.08)))
}

fn title_button_look() -> Look {
    Look::new()
        .min_w_0()
        .cursor_pointer()
        .truncate()
        .rounded(theme().radius_sm)
        .text_left()
        .text_size(px(13.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn due_tone_of(task: &Task) -> Look {
    if is_overdue(task) {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn row_look_of(is_tracked: bool, is_open: bool) -> Look {
    let tracked = tracked_look_of(is_tracked);
    let open = open_look_of(is_open);
    cn([task_grid_look(), row_look(), tracked, open])
}

fn tracked_look_of(is_tracked: bool) -> Look {
    if is_tracked {
        return tracked_row_look();
    }
    Look::new()
}

fn open_look_of(is_open: bool) -> Look {
    if is_open {
        return open_row_look();
    }
    Look::new()
}

fn title_look_of(status: StatusId) -> Look {
    let is_done = status == StatusId::Done;
    if is_done {
        return cn([
            title_button_look(),
            Look::new().text_color(theme().muted_foreground),
        ]);
    }
    title_button_look()
}

struct DueDate {
    key: Key,
    task: Task,
}

component!(DueDate);

impl DueDate {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
        }
    }
}

impl RenderOnce for DueDate {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, .. } = self;

        let Some(due) = &task.due else {
            return Empty.into_any_element();
        };
        let label = due_label_of(due);
        let tone = due_tone_of(&task);
        let tone_look = cn([Look::new().text_xs().line_height(rems(1.0)).tabular(), tone]);
        let is_late = is_overdue(&task);
        div()
            .look(tone_look)
            .child(label)
            .when(is_late, |parent| {
                parent.child(div().look(Look::new().sr_only()).child(", overdue"))
            })
            .into_any_element()
    }
}

pub struct TaskRow {
    key: Key,
    task: Task,
    is_open: bool,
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
            is_open: false,
            presence,
            handlers,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl RenderOnce for TaskRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            is_open,
            presence,
            handlers,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let number = task.number;
        let tracker = tracker_of(&task);
        let is_tracked = tracker.is_some();
        let sub_tasks = sub_task_count_of(&task);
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
        let id_look = cn([
            id_cell_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .text_xs()
                .line_height(rems(1.0))
                .tabular(),
        ]);
        let task_key = task_key_of(&task);
        div()
            .look(cn([presence.look(), row_look_of(is_tracked, is_open)]))
            .role(Role::Row)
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
                        html::button()
                            .look(title_look_of(task.status))
                            .aria_haspopup("dialog")
                            .on_click(move |_| handlers.on_open.call(number))
                            .child(task.title.clone()),
                    )
                    .when_some(sub_tasks, |parent, count| {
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
                    .child(DueDate::new(task.clone())),
            )
            .carried(presence)
    }
}
