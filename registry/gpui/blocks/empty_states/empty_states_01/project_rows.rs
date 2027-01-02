use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FolderIcon, TrashIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::motion_parts::height_presence_of;

#[derive(Clone, PartialEq)]
pub struct Project {
    pub id: String,
    pub name: String,
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

struct ProjectTile {
    key: Key,
}

component!(ProjectTile);

impl ProjectTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProjectTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .size_7()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_md),
            )
            .child(FolderIcon::new().look(Look::new().size_3p5()))
    }
}

pub struct ProjectRow {
    key: Key,
    project: Project,
    presence: PresenceRow,
    on_delete: EventHandler<String>,
}

component!(ProjectRow);

#[allow(dead_code)]
impl ProjectRow {
    #[track_caller]
    pub fn new(project: Project, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            project,
            presence,
            on_delete: Callback::new(|_| {}),
        }
    }

    pub fn on_delete(mut self, on_delete: impl Fn(String) + 'static) -> Self {
        self.on_delete = Callback::new(on_delete);
        self
    }
}

impl RenderOnce for ProjectRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            project,
            presence,
            on_delete,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let delete_label = format!("Delete {}", project.name);
        let project_id = project.id.clone();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(3.5))
                            .items_center()
                            .gap_3()
                            .pl_3()
                            .pr_2(),
                    )
                    .child(ProjectTile::new())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(project.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("No tasks yet"),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(delete_label)
                            .on_click(move |_| on_delete.call(project_id.clone()))
                            .child(TrashIcon::new()),
                    ),
            )
            .carried(presence)
    }
}

pub struct DraftProjectRow {
    key: Key,
    presence: PresenceRow,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(DraftProjectRow);

#[allow(dead_code)]
impl DraftProjectRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            on_create: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn on_create(mut self, on_create: impl Fn(String) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for DraftProjectRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            on_create,
            on_cancel,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let name = use_signal(window, cx, String::new);
        let trimmed = name.read().trim().to_string();
        let can_create = !trimmed.is_empty();
        let submit = {
            let name = name.clone();
            move |_: FormEvent| {
                prevent_default();
                let trimmed = name.peek().trim().to_string();
                if trimmed.is_empty() {
                    return;
                }
                on_create.call(trimmed);
            }
        };
        let cancel_on_escape = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                on_cancel.call(());
            }
        };
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(control::form(
                submit,
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h(rems(3.5))
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_3()
                            .py_2p5(),
                    )
                    .child(ProjectTile::new())
                    .child(
                        Input::new()
                            .look(Look::new().min_w_0().flex_1().flex_basis(rems(10.0)))
                            .value(name.to_string())
                            .on_value_change(move |text: String| name.set(text))
                            .on_key_down(cancel_on_escape)
                            .on_mounted(focus_mounted)
                            .aria_label("Project name")
                            .placeholder("Project name"),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_cancel.call(()))
                                    .child("Cancel"),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .disabled(!can_create)
                                    .child("Create"),
                            ),
                    ),
            ))
            .carried(presence)
    }
}
