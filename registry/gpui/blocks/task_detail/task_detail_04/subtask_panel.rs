use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::kbd::Kbd;

use super::data::Subtask;
use super::motion_parts::height_presence_of;
use super::work_glyphs::{PersonAvatar, StrikeTitle};
use super::work_model::{key_of, person_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn add_form_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .h_9()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .border_dashed()
        .pl_2()
        .pr_1p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_within(|look| look.border_color(theme().foreground.opacity(0.35)))
}

fn title_input_look() -> Look {
    Look::new()
        .h_8()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn kbd_look_of(can_add: bool) -> Look {
    if can_add {
        return Look::new().transition(Moves::OPACITY, 150, Curve::Default);
    }
    cn([
        Look::new().transition(Moves::OPACITY, 150, Curve::Default),
        Look::new().opacity(0.0),
    ])
}

fn subtask_key_of(subtask: &Subtask) -> String {
    subtask.id.clone()
}

struct SubtaskRow {
    key: Key,
    subtask: Subtask,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<String>,
}

component!(SubtaskRow);

impl SubtaskRow {
    #[track_caller]
    pub fn new(subtask: Subtask, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            subtask,
            presence,
            motion,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for SubtaskRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            subtask,
            presence,
            motion,
            on_toggle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let key = key_of(subtask.number);
        let toggled_id = subtask.id.clone();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                html::label()
                    .look(row_look())
                    .child(
                        Checkbox::new()
                            .checked(subtask.is_done)
                            .on_checked_change(move |_| on_toggle.call(toggled_id.clone())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .w_16()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular()
                                    .sm(|look| look.block()),
                            )
                            .child(key),
                    )
                    .child(
                        StrikeTitle::new()
                            .look(Look::new().flex_1())
                            .title(subtask.title.clone())
                            .is_done(subtask.is_done),
                    )
                    .when_some(subtask.assignee_id, |parent, assignee_id| {
                        parent.child(
                            PersonAvatar::new(person_of(assignee_id))
                                .look(Look::new().size_5().text_size(px(9.0))),
                        )
                    }),
            )
            .carried(presence)
    }
}

pub struct SubtaskPanel {
    key: Key,
    subtasks: Vec<Subtask>,
    on_toggle: EventHandler<String>,
    on_add: EventHandler<String>,
}

component!(SubtaskPanel);

#[allow(dead_code)]
impl SubtaskPanel {
    #[track_caller]
    pub fn new(subtasks: Vec<Subtask>) -> Self {
        Self {
            key: Key::here(),
            subtasks,
            on_toggle: Callback::new(|_| {}),
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(String) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for SubtaskPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            subtasks,
            on_toggle,
            on_add,
            ..
        } = self;

        let title = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let typed = title();
        let can_add = !typed.trim().is_empty();
        let list = use_presence_list(window, cx, &subtasks, subtask_key_of, PresenceMode::Sync);
        let rows = list.rows();
        let add = {
            let title = title.clone();
            move |_: FormEvent| {
                prevent_default();
                let trimmed = title.peek().trim().to_string();
                if trimmed.is_empty() {
                    return;
                }
                on_add.call(trimmed);
                title.set(String::new());
            }
        };
        let handle_key_down = {
            let title = title.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    title.set(String::new());
                }
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        SubtaskRow::new(row.item, row.presence, motion)
                            .key(row.key.clone())
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                    })),
            )
            .child(control::form(
                add,
                div()
                    .look(add_form_look())
                    .child(
                        PlusIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        html::input()
                            .look(title_input_look())
                            .value(typed)
                            .on_input(move |event| title.set(event.value()))
                            .on_key_down(handle_key_down)
                            .aria_label("New sub-task title")
                            .placeholder("Add a sub-task"),
                    )
                    .child(
                        Kbd::new()
                            .look(kbd_look_of(can_add))
                            .data("aria-hidden", true)
                            .child("Enter"),
                    )
                    .child(
                        html::button()
                            .look(Look::new().sr_only())
                            .r#type("submit")
                            .child("Add sub-task"),
                    ),
            ))
    }
}
