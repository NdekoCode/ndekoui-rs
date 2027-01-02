use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::data::{TaskDetail, WorkedTime};
use super::detail_model::{duration_label, person_of, worked_minutes_of};
use super::task_glyphs::PersonAvatar;

fn limit_share_of(worked: u32, estimate: u32) -> f64 {
    if estimate == 0 {
        return 0.0;
    }
    let worked_share = f64::from(worked);
    let estimate_share = f64::from(estimate);
    let share = worked_share / estimate_share;
    share.min(1.0)
}

fn verdict_of(worked: u32, estimate: Option<u32>) -> String {
    let Some(estimate) = estimate else {
        return "Add an estimate to compare the time spent".to_string();
    };
    if worked <= estimate {
        let left = estimate - worked;
        let left_label = duration_label(left);
        return format!("{left_label} left");
    }
    let over = worked - estimate;
    let over_label = duration_label(over);
    format!("{over_label} over the estimate")
}

fn is_over_of(worked: u32, estimate: Option<u32>) -> bool {
    estimate.is_some_and(|limit| worked > limit)
}

fn scale_style_of(share: f64) -> Look {
    Look::new().scale_x(share as f32)
}

fn limit_style_of(worked: u32, limit: u32) -> Look {
    let share = limit_share_of(worked, limit);
    scale_style_of(share)
}

fn limit_bar_look_of(is_over: bool) -> Look {
    let over_look = is_over.then(|| Look::new().bg(theme().destructive));
    let over_looks = over_look.unwrap_or_default();
    let under_look = (!is_over).then(|| Look::new().bg(theme().primary));
    let under_looks = under_look.unwrap_or_default();
    cn([
        Look::new()
            .absolute()
            .inset_0()
            .origin(0.0, 0.5)
            .rounded_full()
            .transition(Moves::MOVE, 300, Curve::OutStrong),
        over_looks,
        under_looks,
    ])
}

fn verdict_look_of(is_over: bool) -> Look {
    let over_look = is_over.then(|| Look::new().text_color(theme().destructive_ink));
    let over_looks = over_look.unwrap_or_default();
    let under_look = (!is_over).then(|| Look::new().text_color(theme().muted_foreground));
    let under_looks = under_look.unwrap_or_default();
    cn([
        Look::new().text_xs().line_height(rems(1.0)),
        over_looks,
        under_looks,
    ])
}

fn share_of(minutes: u32, worked: u32) -> f64 {
    let minutes_share = f64::from(minutes);
    let worked_share = f64::from(worked);
    minutes_share / worked_share
}

struct WorkedRow {
    key: Key,
    entry: WorkedTime,
    worked: u32,
}

component!(WorkedRow);

impl WorkedRow {
    #[track_caller]
    pub fn new(entry: WorkedTime) -> Self {
        Self {
            key: Key::here(),
            entry,
            worked: 0,
        }
    }

    pub fn worked(mut self, worked: u32) -> Self {
        self.worked = worked;
        self
    }
}

impl RenderOnce for WorkedRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, worked, .. } = self;

        let person = person_of(entry.person_id);
        let share = share_of(entry.minutes, worked);
        let share_style = scale_style_of(share);
        let minutes_label = duration_label(entry.minutes);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(PersonAvatar::new(person))
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(person.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.1))
                            .relative()
                            .h_1()
                            .w_12()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(
                        div().look(cn([
                            share_style,
                            Look::new()
                                .bg(theme().primary.opacity(0.7))
                                .absolute()
                                .inset_0()
                                .origin(0.0, 0.5)
                                .rounded_full(),
                        ])),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w(rems(3.5))
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(minutes_label),
            )
    }
}

pub struct TimeSummary {
    key: Key,
    task: TaskDetail,
}

component!(TimeSummary);

#[allow(dead_code)]
impl TimeSummary {
    #[track_caller]
    pub fn new(task: TaskDetail) -> Self {
        Self {
            key: Key::here(),
            task,
        }
    }
}

impl RenderOnce for TimeSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, .. } = self;

        let worked = worked_minutes_of(&task);
        let estimate = task.estimate_minutes;
        let has_worked = worked > 0;
        let is_over = is_over_of(worked, estimate);
        let worked_label = duration_label(worked);
        let verdict = verdict_of(worked, estimate);
        if !has_worked {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .py_1()
                        .text_size(px(13.0)),
                )
                .child("No time tracked on this task yet")
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_3().py_1())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                                    .child(worked_label),
                            )
                            .when_some(estimate, |parent, limit| {
                                parent.child(
                                    html::inline()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child(" of ")
                                        .child(
                                            div()
                                                .look(Look::new().tabular())
                                                .child(duration_label(limit)),
                                        )
                                        .child(" estimated"),
                                )
                            }),
                    )
                    .when_some(estimate, |parent, limit| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.1))
                                        .relative()
                                        .h_1p5()
                                        .overflow_hidden()
                                        .rounded_full(),
                                )
                                .child(div().look(cn([
                                    limit_style_of(worked, limit),
                                    limit_bar_look_of(is_over),
                                ]))),
                        )
                    })
                    .child(div().look(verdict_look_of(is_over)).child(verdict)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .children(
                        task.worked
                            .clone()
                            .into_iter()
                            .map(|entry| WorkedRow::new(entry).key(entry.person_id).worked(worked)),
                    ),
            )
            .into_any_element()
    }
}
