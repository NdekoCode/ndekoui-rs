use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::parts::motion_parts::RollingCount;
use super::parts::people::person_of;
use super::parts::subtask_data::{Subtask, done_count_of, first_subtasks, is_done, with_toggled};
use super::parts::subtask_parts::{PersonAvatar, ProgressRing, StrikeTitle};

const FIRST_COUNT: usize = 5;

struct ChecklistRow {
    key: Key,
    subtask: Subtask,
    on_toggle: EventHandler<String>,
}

component!(ChecklistRow);

impl ChecklistRow {
    #[track_caller]
    pub fn new(subtask: Subtask) -> Self {
        Self {
            key: Key::here(),
            subtask,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ChecklistRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            subtask, on_toggle, ..
        } = self;

        let is_checked = is_done(&subtask);
        let id = subtask.id.clone();
        let avatar = subtask.assignee_id.map(|assignee_id| {
            PersonAvatar::new(person_of(assignee_id))
                .look(Look::new().ml_auto())
                .into_any_element()
        });
        div().child(
            html::label()
                .look(
                    Look::new()
                        .flex()
                        .h_9()
                        .cursor_pointer()
                        .items_center()
                        .gap_3()
                        .rounded(theme().radius_lg)
                        .px_2()
                        .hover(|look| look.bg(theme().foreground.opacity(0.03))),
                )
                .child(
                    Checkbox::new()
                        .checked(is_checked)
                        .on_checked_change(move |_| on_toggle.call(id.clone())),
                )
                .child(
                    StrikeTitle::new()
                        .title(subtask.title.clone())
                        .is_done(is_checked),
                )
                .children(avatar),
        )
    }
}

pub struct Subtask01 {
    key: Key,
}

component!(Subtask01);
ndekoui_gpui::default_new!(Subtask01);

#[allow(dead_code)]
impl Subtask01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let subtasks = use_signal(window, cx, || first_subtasks(FIRST_COUNT));
        let shown = subtasks();
        let done_count = done_count_of(&shown);
        let total = shown.len();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Sub-tasks")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Sub-tasks"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(ProgressRing::new().done(done_count).total(total))
                            .child(
                                div()
                                    .look(Look::new().flex().tabular())
                                    .data("aria-hidden", true)
                                    .child(RollingCount::new().value(done_count))
                                    .child(format!("/{total}")),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("{done_count} of {total} done")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_2().flex().flex_col())
                    .role(Role::List)
                    .children(shown.into_iter().map(|subtask| {
                        ChecklistRow::new(subtask.clone())
                            .key(subtask.id.clone())
                            .on_toggle({
                                let subtasks = subtasks.clone();
                                move |subtask_id: String| {
                                    let next = with_toggled(&subtasks.peek(), &subtask_id);
                                    subtasks.set(next);
                                }
                            })
                    })),
            )
    }
}
