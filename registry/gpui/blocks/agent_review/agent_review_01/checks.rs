use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{CHECK_COUNT, CHECKS};
use super::session::{Check, Checks, check_at, passed_count_of};

fn fill_of(passed: usize) -> Look {
    let share = passed as f64 / CHECK_COUNT as f64;
    Look::new().scale_x(share as f32)
}

struct CheckRow {
    key: Key,
    name: &'static str,
    check: Check,
}

component!(CheckRow);

impl CheckRow {
    #[track_caller]
    pub fn new(check: Check) -> Self {
        Self {
            key: Key::here(),
            name: "",
            check,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for CheckRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, check, .. } = self;

        let is_running = check.status == CallStatus::Running;
        let is_rerun = check.attempt > 1;
        let attempt = check.attempt;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_9()
                    .items_center()
                    .gap_2p5()
                    .text_size(px(13.0)),
            )
            .child(CallStatusMark::new().status(check.status))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(name),
            )
            .when(is_rerun, |parent| {
                parent.child(
                    Badge::new()
                        .look(
                            Look::new()
                                .transition(Moves::OPACITY, 300, Curve::Default)
                                .starting(|look| look.opacity(0.0)),
                        )
                        .variant(BadgeVariant::Secondary)
                        .child(format!("Run {attempt}")),
                )
            })
            .child(
                LiveDuration::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_10()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .item(check.span)
                    .is_running(is_running),
            )
    }
}

pub struct ChecksBox {
    key: Key,
    checks: Option<Checks>,
}

component!(ChecksBox);
ndekoui_gpui::default_new!(ChecksBox);

#[allow(dead_code)]
impl ChecksBox {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            checks: None,
        }
    }

    pub fn checks(mut self, checks: Checks) -> Self {
        self.checks = Some(checks);
        self
    }
}

impl RenderOnce for ChecksBox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { checks, .. } = self;

        let passed = passed_count_of(&checks);
        let passed_value = passed as f64;
        let fill_style = fill_of(passed);
        let has_checks = checks.is_some();

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Checks")
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Checks"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_xl()
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(passed_value),
                            )
                            .child(format!(" of {CHECK_COUNT} passed")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::ProgressIndicator)
                    .aria_label("Checks passed")
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value((CHECK_COUNT) as f64)
                    .aria_numeric_value((passed) as f64)
                    .child(
                        div().look(cn([
                            fill_style,
                            Look::new()
                                .bg(theme().success)
                                .h_full()
                                .origin(0.0, 0.5)
                                .rounded_full()
                                .transition(Moves::MOVE, 500, Curve::OutStrong),
                        ])),
                    ),
            )
            .map(|parent| {
                if has_checks {
                    return parent.child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(CHECKS.iter().map(|info| {
                                CheckRow::new(check_at(&checks, info.id))
                                    .key(info.name)
                                    .name(info.name)
                            })),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child("Checks start when the pull request opens"),
                )
            })
    }
}
