use gpui::{Empty, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::motion::{PresenceMotion, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::kbd::Kbd;

use super::data::{IssueTypeId, StatusId};
use super::task_glyphs::{IssueTypeGem, StatusGlyph};
use super::task_grid::{
    draft_title_cell_look, id_cell_look, priority_cell_look, row_look, task_grid_look,
};
use super::task_model::status_of;

fn title_input_look() -> Look {
    Look::new()
        .h_7()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn new_task_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("New task in {name}")
}

pub struct DraftRow {
    key: Key,
    status: StatusId,
    is_drafting: bool,
    motion: PresenceMotion,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(DraftRow);

#[allow(dead_code)]
impl DraftRow {
    #[track_caller]
    pub fn new(status: StatusId, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            is_drafting: false,
            motion,
            on_create: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn is_drafting(mut self, is_drafting: bool) -> Self {
        self.is_drafting = is_drafting;
        self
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

impl RenderOnce for DraftRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            is_drafting,
            motion,
            on_create,
            on_cancel,
            ..
        } = self;

        let presence = use_presence(window, cx, is_drafting, motion);
        let title = use_signal(window, cx, String::new);
        if !presence.is_mounted() {
            return Empty.into_any_element();
        }
        let submit = {
            let on_cancel = on_cancel.clone();
            let title = title.clone();
            move || {
                let trimmed = title.peek().trim().to_string();
                if trimmed.is_empty() {
                    on_cancel.call(());
                    return;
                }
                on_create.call(trimmed);
            }
        };
        let handle_key_down = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    submit();
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    on_cancel.call(());
                }
            }
        };
        let handle_blur = {
            let title = title.clone();
            move |_| {
                let is_empty = title.peek().trim().is_empty();
                if is_empty {
                    on_cancel.call(());
                }
            }
        };
        let start_draft = {
            let title = title.clone();
            move |event: FocusHandle| {
                title.set(String::new());
                spawn(async move {
                    control::focus(&event);
                });
            }
        };
        let own_row_look = cn([
            task_grid_look(),
            row_look(),
            Look::new().bg(theme().primary.opacity(0.04)),
        ]);
        let id_look = cn([
            id_cell_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .text_xs()
                .line_height(rems(1.0)),
        ]);
        let title_look = cn([
            Look::new().flex().min_w_0().items_center().gap_2(),
            draft_title_cell_look(),
        ]);
        div()
            .look(cn([presence.look(), own_row_look]))
            .role(Role::Row)
            .child(div().look(Look::new()).role(Role::Cell))
            .child(div().look(priority_cell_look()).role(Role::Cell))
            .child(div().look(id_look).role(Role::Cell).child("New"))
            .child(
                div()
                    .look(Look::new().flex().size_7().items_center().justify_center())
                    .role(Role::Cell)
                    .child(StatusGlyph::new(status)),
            )
            .child(
                div()
                    .look(title_look)
                    .role(Role::Cell)
                    .child(IssueTypeGem::new(IssueTypeId::Task))
                    .child(
                        html::input()
                            .look(title_input_look())
                            .value(title.to_string())
                            .on_input(move |event| title.set(event.value()))
                            .on_key_down(handle_key_down)
                            .on_blur(handle_blur)
                            .on_mounted(start_draft)
                            .aria_label(new_task_label_of(status))
                            .placeholder("Task title"),
                    )
                    .child(
                        Kbd::new()
                            .look(Look::new().hidden().sm(|look| look.flex()))
                            .child("Enter"),
                    ),
            )
            .carried(presence)
            .into_any_element()
    }
}
