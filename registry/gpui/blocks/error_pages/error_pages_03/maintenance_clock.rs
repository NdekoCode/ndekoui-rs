use std::sync::OnceLock;

use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_agent_run::use_now;

use super::data::WINDOW;

const SECOND_MS: f64 = 1000.0;

const MINUTE_MS: f64 = 60_000.0;

const TICK_MS: u64 = 1000;

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

const LEFT_AT_LOAD: f64 = WINDOW.planned_ms - WINDOW.started_before_load_ms;

#[derive(Clone, Copy, PartialEq)]
struct Left {
    minutes: f64,
    seconds: f64,
}

fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn started_at() -> f64 {
    loaded_at() - WINDOW.started_before_load_ms
}

fn ends_at() -> f64 {
    started_at() + WINDOW.planned_ms
}

fn planned_minutes() -> f64 {
    let minutes = WINDOW.planned_ms / MINUTE_MS;
    minutes.round()
}

fn left_of(remaining_ms: f64) -> Left {
    let total_seconds = (remaining_ms / SECOND_MS).ceil();
    let minutes = (total_seconds / 60.0).floor();
    let seconds = total_seconds % 60.0;
    Left { minutes, seconds }
}

fn two_digits(value: f64) -> String {
    format!("{value:0>2}")
}

fn share_of(now: f64) -> f64 {
    let elapsed = now - started_at();
    let share = elapsed / WINDOW.planned_ms;
    share.clamp(0.0, 1.0)
}

fn started_line_of(now: f64) -> String {
    let elapsed = now - started_at();
    let minutes = (elapsed / MINUTE_MS).floor();
    if minutes < 1.0 {
        return "Started less than a minute ago".to_string();
    }
    if minutes < 2.0 {
        return "Started 1 minute ago".to_string();
    }
    format!("Started {minutes} minutes ago")
}

fn spoken_left_of(left: Left) -> String {
    if left.minutes < 1.0 {
        return "Less than a minute left".to_string();
    }
    if left.minutes < 2.0 {
        return "About 1 minute left".to_string();
    }
    let minutes = left.minutes;
    format!("About {minutes} minutes left")
}

fn remaining_of(now: f64) -> f64 {
    if now <= 0.0 {
        return LEFT_AT_LOAD;
    }
    let remaining = ends_at() - now;
    remaining.max(0.0)
}

fn bar_share_of(now: f64) -> f64 {
    if now <= 0.0 {
        return 1.0 - LEFT_AT_LOAD / WINDOW.planned_ms;
    }
    share_of(now)
}

fn started_text_of(now: f64) -> String {
    if now <= 0.0 {
        return "Started a few minutes ago".to_string();
    }
    started_line_of(now)
}

fn clock_text_of(left: Left) -> String {
    let minutes = two_digits(left.minutes);
    let seconds = two_digits(left.seconds);
    format!("{minutes}:{seconds}")
}

fn seconds_text_of(left: Left) -> String {
    let seconds = two_digits(left.seconds);
    format!(":{seconds}")
}

fn bar_style_of(share: f64) -> Look {
    Look::new().scale_x(share as f32)
}

pub struct MaintenanceClock {
    key: Key,
}

component!(MaintenanceClock);
ndekoui_gpui::default_new!(MaintenanceClock);

#[allow(dead_code)]
impl MaintenanceClock {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MaintenanceClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = use_now(window, cx, TICK_MS, true);
        let current = now();
        let has_clock = current > 0.0;
        let remaining = remaining_of(current);
        let left = left_of(remaining);
        let is_over = remaining <= 0.0;
        let share = bar_share_of(current);
        let bar_style = bar_style_of(share);
        let started_text = started_text_of(current);
        let planned = planned_minutes();
        let spoken = spoken_left_of(left);
        let clock_text = clock_text_of(left);
        let seconds_text = seconds_text_of(left);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Back in about"),
                    )
                    .when(is_over, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(28.0))
                                        .line_height(relative(1.0))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child("Any minute now"),
                        )
                    })
                    .when(!is_over, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(28.0))
                                        .line_height(relative(1.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular(),
                                )
                                .child(div().look(Look::new().sr_only()).child(spoken))
                                .when(!has_clock, |parent| {
                                    parent.child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child(clock_text),
                                    )
                                })
                                .when(has_clock, |parent| {
                                    parent.child(
                                        div()
                                            .look(Look::new().flex().items_baseline())
                                            .data("aria-hidden", true)
                                            .child(
                                                MotionNumber::new()
                                                    .value(left.minutes)
                                                    .format(TWO_DIGITS),
                                            )
                                            .child(div().child(seconds_text)),
                                    )
                                }),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .child(
                                div().look(cn([
                                    bar_style,
                                    Look::new()
                                        .bg(theme().info)
                                        .h_full()
                                        .origin(0.0, 0.5)
                                        .rounded_full()
                                        .transition(Moves::MOVE, 1000, Curve::Linear),
                                ])),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_wrap()
                                    .justify_between()
                                    .gap_x_3()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(started_text))
                            .child(div().child(format!("Planned for {planned} minutes"))),
                    ),
            )
    }
}
