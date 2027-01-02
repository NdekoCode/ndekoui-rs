use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::checkbox::Checkbox;

use super::data::task_of;

fn row_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_2()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn title_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn done_look_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through()
            .text_decoration_color(theme().foreground.opacity(0.3));
    }
    Look::new()
}

fn task_id_of(id: &&'static str) -> &'static str {
    id
}

fn task_press_of(id: &str) -> String {
    format!("task-{id}")
}

fn is_task_pressed(pressed: Option<&str>, id: &str) -> bool {
    let press = task_press_of(id);
    pressed == Some(press.as_str())
}

struct TaskRow {
    key: Key,
    id: &'static str,
    is_done: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(TaskRow);

impl TaskRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: "",
            is_done: false,
            is_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            is_done,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let task = task_of(id);
        let own_row_look = cn([row_look(), pressed_quiet_of(is_pressed)]);
        let own_title_look = cn([title_look(), done_look_of(is_done)]);
        html::label()
            .look(own_row_look)
            .child(
                Checkbox::new()
                    .look(Look::new().mt_0p5())
                    .checked(is_done)
                    .on_checked_change(move |_: bool| on_toggle.call(id))
                    .aria_label(task.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .line_height(relative(1.375)),
                    )
                    .child(div().look(own_title_look).child(task.title))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(task.due),
                    ),
            )
    }
}

struct TaskItem {
    key: Key,
    id: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_done: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(TaskItem);

impl TaskItem {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            id: "",
            presence,
            motion,
            is_done: false,
            is_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TaskItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            presence,
            motion,
            is_done,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                TaskRow::new()
                    .id(id)
                    .is_done(is_done)
                    .is_pressed(is_pressed)
                    .on_toggle(move |event| on_toggle.call(event)),
            )
            .carried(presence)
    }
}

pub struct TodoList {
    key: Key,
    task_ids: Vec<&'static str>,
    done_task_ids: Vec<&'static str>,
    open_count: usize,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
}

component!(TodoList);

#[allow(dead_code)]
impl TodoList {
    #[track_caller]
    pub fn new(task_ids: Vec<&'static str>, done_task_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            task_ids,
            done_task_ids,
            open_count: 0,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn open_count(mut self, open_count: usize) -> Self {
        self.open_count = open_count;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TodoList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task_ids,
            done_task_ids,
            open_count,
            pressed,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(window, cx, &task_ids, task_id_of, PresenceMode::Sync);
        let rows = list.rows();
        html::tag()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .data("section=tasks", true)
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("To do"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_baseline()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(MotionNumber::new().value(open_count as f64))
                            .child(div().look(Look::new()).child("left")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        TaskItem::new(row.presence, motion)
                            .key(row.key)
                            .id(row.item)
                            .is_done(done_task_ids.contains(&row.item))
                            .is_pressed(is_task_pressed(pressed, row.item))
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                    })),
            )
    }
}
