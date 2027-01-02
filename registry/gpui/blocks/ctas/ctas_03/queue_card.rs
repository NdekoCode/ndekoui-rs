use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::LoaderIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{QUEUE, QueueTask, TASKS};
use super::session::TaskStatus;

fn row_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .h_11()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

const STATUS_WORDS: [&str; 3] = ["Open", "Replying", "Done"];

const fn status_word_of(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Open => "Open",
        TaskStatus::Replying => "Replying",
        TaskStatus::Done => "Done",
    }
}

const fn status_key_of(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Open => "open",
        TaskStatus::Replying => "replying",
        TaskStatus::Done => "done",
    }
}

const fn status_rank_of(status: TaskStatus) -> f64 {
    match status {
        TaskStatus::Open => 0.0,
        TaskStatus::Replying => 1.0,
        TaskStatus::Done => 2.0,
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn dimmed_of(status: TaskStatus) -> Look {
    if status == TaskStatus::Done {
        return Look::new().opacity(0.6);
    }
    Look::new()
}

fn status_glyph(status: TaskStatus) -> AnyElement {
    match status {
        TaskStatus::Done => DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .into_any_element(),
        TaskStatus::Replying => LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        TaskStatus::Open => div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().foreground.opacity(0.25))
                    .size_3p5()
                    .rounded_full(),
            )
            .into_any_element(),
    }
}

fn status_at(tasks: &[TaskStatus], index: usize) -> TaskStatus {
    let found = tasks.get(index);
    let found = found.copied();
    found.unwrap_or(TaskStatus::Open)
}

struct QueueRow {
    key: Key,
    task: &'static QueueTask,
    status: TaskStatus,
}

component!(QueueRow);

impl QueueRow {
    #[track_caller]
    pub fn new(task: &'static QueueTask, status: TaskStatus) -> Self {
        Self {
            key: Key::here(),
            task,
            status,
        }
    }
}

impl RenderOnce for QueueRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, status, .. } = self;

        let word = status_word_of(status);
        let dimmed = dimmed_of(status);
        let own_row_look = cn([row_look(), dimmed]);
        div()
            .look(own_row_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .size(px(18.0))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center(),
                    )
                    .child(
                        Swap::new()
                            .swap_key(status_key_of(status))
                            .content({ move || status_glyph(status) }),
                    ),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(div().look(Look::new().sr_only()).child(format!("{word}: ")))
                    .child(task.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w(rems(3.5))
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .data("aria-hidden", true)
                    .child(
                        WordRoll::new()
                            .text(word)
                            .labels(status_words())
                            .value(status_rank_of(status)),
                    ),
            )
    }
}

pub struct QueueCard {
    key: Key,
    tasks: Vec<TaskStatus>,
    resolved: usize,
}

component!(QueueCard);

#[allow(dead_code)]
impl QueueCard {
    #[track_caller]
    pub fn new(tasks: Vec<TaskStatus>) -> Self {
        Self {
            key: Key::here(),
            tasks,
            resolved: 0,
        }
    }

    pub fn resolved(mut self, resolved: usize) -> Self {
        self.resolved = resolved;
        self
    }
}

impl RenderOnce for QueueCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tasks, resolved, ..
        } = self;

        let resolved_value = resolved as f64;
        let total = TASKS.len();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(QUEUE.title),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child(QUEUE.badge),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_shrink_0()
                                    .items_baseline()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(MotionNumber::new().value(resolved_value))
                            .child(div().child(format!("of {total} done"))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .aria_label("Conversations waiting")
                    .children(TASKS.iter().enumerate().map(|(index, task)| {
                        QueueRow::new(task, status_at(&tasks, index)).key(task.id)
                    })),
            )
    }
}
