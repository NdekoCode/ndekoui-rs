use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, PlusIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{StatusId, Task};
use super::draft_row::DraftRow;
use super::motion_parts::{fade_presence, height_presence_of};
use super::task_glyphs::StatusGlyph;
use super::task_grid::{band_fill_look, count_chip_look, task_grid_look};
use super::task_model::{count_label, status_of};
use super::task_row::{TaskRow, TaskRowHandlers};

fn fold_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_neg_1()
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn fold_label_of(name: &str, is_collapsed: bool) -> String {
    if is_collapsed {
        return format!("Show {name}");
    }
    format!("Fold {name}")
}

fn chevron_look_of(is_collapsed: bool) -> Look {
    if is_collapsed {
        return cn([chevron_look(), Look::new().rotate(-90.0)]);
    }
    chevron_look()
}

fn task_number_of(task: &Task) -> u32 {
    task.number
}

struct GroupBody {
    key: Key,
    status: StatusId,
    tasks: Vec<Task>,
    open_task_id: Option<u32>,
    is_drafting: bool,
    on_create: EventHandler<String>,
    on_cancel_draft: EventHandler<()>,
    handlers: TaskRowHandlers,
}

roots!(GroupBody);

impl GroupBody {
    #[track_caller]
    pub fn new(status: StatusId, tasks: Vec<Task>, handlers: TaskRowHandlers) -> Self {
        Self {
            key: Key::here(),
            status,
            tasks,
            open_task_id: None,
            is_drafting: false,
            on_create: Callback::new(|_| {}),
            on_cancel_draft: Callback::new(|_| {}),
            handlers,
        }
    }

    pub fn open_task_id(mut self, open_task_id: u32) -> Self {
        self.open_task_id = Some(open_task_id);
        self
    }

    pub fn is_drafting(mut self, is_drafting: bool) -> Self {
        self.is_drafting = is_drafting;
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(String) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel_draft(mut self, on_cancel_draft: impl Fn(()) + 'static) -> Self {
        self.on_cancel_draft = Callback::new(on_cancel_draft);
        self
    }
}

impl RenderRoots for GroupBody {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            status,
            tasks,
            open_task_id,
            is_drafting,
            on_create,
            on_cancel_draft,
            handlers,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = height_presence_of(should_reduce_motion());
        let list = use_presence_list(window, cx, &tasks, task_number_of, PresenceMode::Sync);
        let rows = list.rows();
        Roots::new()
            .child(
                DraftRow::new(status, row_motion)
                    .is_drafting(is_drafting)
                    .on_create(move |event| on_create.call(event))
                    .on_cancel(move |event| on_cancel_draft.call(event)),
            )
            .children(rows.into_iter().map(|row| {
                TaskRow::new(row.item, row.presence, handlers.clone())
                    .key(row.key.to_string())
                    .is_open(open_task_id == Some(row.key))
            }))
    }
}

pub struct TaskGroup {
    key: Key,
    status: StatusId,
    presence: PresenceRow,
    tasks: Vec<Task>,
    open_task_id: Option<u32>,
    is_collapsed: bool,
    is_drafting: bool,
    on_toggle_collapsed: EventHandler<StatusId>,
    on_start_draft: EventHandler<StatusId>,
    on_create: EventHandler<(StatusId, String)>,
    on_cancel_draft: EventHandler<()>,
    handlers: TaskRowHandlers,
}

component!(TaskGroup);

#[allow(dead_code)]
impl TaskGroup {
    #[track_caller]
    pub fn new(
        status: StatusId,
        presence: PresenceRow,
        tasks: Vec<Task>,
        handlers: TaskRowHandlers,
    ) -> Self {
        Self {
            key: Key::here(),
            status,
            presence,
            tasks,
            open_task_id: None,
            is_collapsed: false,
            is_drafting: false,
            on_toggle_collapsed: Callback::new(|_| {}),
            on_start_draft: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
            on_cancel_draft: Callback::new(|_| {}),
            handlers,
        }
    }

    pub fn open_task_id(mut self, open_task_id: u32) -> Self {
        self.open_task_id = Some(open_task_id);
        self
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }

    pub fn is_drafting(mut self, is_drafting: bool) -> Self {
        self.is_drafting = is_drafting;
        self
    }

    pub fn on_toggle_collapsed(mut self, on_toggle_collapsed: impl Fn(StatusId) + 'static) -> Self {
        self.on_toggle_collapsed = Callback::new(on_toggle_collapsed);
        self
    }

    pub fn on_start_draft(mut self, on_start_draft: impl Fn(StatusId) + 'static) -> Self {
        self.on_start_draft = Callback::new(on_start_draft);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn((StatusId, String)) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel_draft(mut self, on_cancel_draft: impl Fn(()) + 'static) -> Self {
        self.on_cancel_draft = Callback::new(on_cancel_draft);
        self
    }
}

impl RenderOnce for TaskGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            tasks,
            open_task_id,
            is_collapsed,
            is_drafting,
            on_toggle_collapsed,
            on_start_draft,
            on_create,
            on_cancel_draft,
            handlers,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let body_motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, fade_presence());
        let meta = status_of(status);
        let is_open = !is_collapsed;
        let body = use_presence(window, cx, is_open, body_motion);
        let count = tasks.len();
        let count_value = count as f64;
        let count_text = count_label(count, "task", "tasks");
        let fold_label = fold_label_of(meta.name, is_collapsed);
        let band_look = cn([
            task_grid_look(),
            band_fill_look(),
            Look::new().sticky().top_9().z(10).h_9(),
        ]);
        let add_label = format!("Add a task to {}", meta.name);
        let create = {
            let status = status.clone();
            move |title: String| on_create.call((status, title))
        };
        div()
            .look(presence.look())
            .role(Role::RowGroup)
            .aria_label(meta.name)
            .child(
                div()
                    .look(band_look)
                    .role(Role::Row)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .col_start(1)
                                    .col_end(-2)
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_2(),
                            )
                            .role(Role::Cell)
                            .child(
                                html::button()
                                    .look(fold_button_look())
                                    .aria_expanded(is_open)
                                    .aria_label(fold_label)
                                    .on_click({
                                        let status = status.clone();
                                        move |_| on_toggle_collapsed.call(status)
                                    })
                                    .child(
                                        ChevronDownIcon::new().look(chevron_look_of(is_collapsed)),
                                    ),
                            )
                            .child(StatusGlyph::new(status))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(meta.name),
                            )
                            .child(
                                div()
                                    .look(count_chip_look())
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child(MotionNumber::new().value(count_value)),
                                    )
                                    .child(div().look(Look::new().sr_only()).child(count_text)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().justify_end())
                            .role(Role::Cell)
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(add_label)
                                    .on_click({
                                        let status = status.clone();
                                        move |_| on_start_draft.call(status)
                                    })
                                    .child(PlusIcon::new()),
                            ),
                    ),
            )
            .when(body.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), body.look()]))
                        .children(
                            GroupBody::new(status, tasks, handlers)
                                .when_some(open_task_id, |parent, open_task_id| {
                                    parent.open_task_id(open_task_id)
                                })
                                .is_drafting(is_drafting)
                                .on_create(create)
                                .on_cancel_draft(move |event| on_cancel_draft.call(event))
                                .roots(window, cx),
                        )
                        .carried(body),
                )
            })
            .carried(presence)
    }
}
