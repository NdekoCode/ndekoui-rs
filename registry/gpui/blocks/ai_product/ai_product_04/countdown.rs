use std::sync::OnceLock;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::hooks::use_agent_run::use_now;

use super::data::OFFER_LENGTH_MS;

const SECOND_MS: f64 = 1000.0;

const MINUTE_MS: f64 = 60.0 * SECOND_MS;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const DAY_MS: f64 = 24.0 * HOUR_MS;

const TICK_MS: u64 = 1000;

fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn ends_at() -> f64 {
    loaded_at() + OFFER_LENGTH_MS
}

fn two_digits(value: f64) -> String {
    format!("{value:0>2}")
}

fn clock_text_of(remaining_ms: f64) -> String {
    let days = (remaining_ms / DAY_MS).floor();
    let since_day = remaining_ms % DAY_MS;
    let hours = (since_day / HOUR_MS).floor();
    let since_hour = remaining_ms % HOUR_MS;
    let minutes = (since_hour / MINUTE_MS).floor();
    let since_minute = remaining_ms % MINUTE_MS;
    let seconds = (since_minute / SECOND_MS).floor();
    let hours_text = two_digits(hours);
    let minutes_text = two_digits(minutes);
    let seconds_text = two_digits(seconds);
    format!("{days}d {hours_text}:{minutes_text}:{seconds_text}")
}

fn remaining_of(now: f64) -> f64 {
    let has_clock = now > 0.0;
    if !has_clock {
        return OFFER_LENGTH_MS;
    }
    let left = ends_at() - now;
    left.max(0.0)
}

pub struct Countdown {
    key: Key,
}

component!(Countdown);
ndekoui_gpui::default_new!(Countdown);

#[allow(dead_code)]
impl Countdown {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Countdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = use_now(window, cx, TICK_MS, true);
        let remaining = remaining_of(now());
        let clock_text = clock_text_of(remaining);
        let is_over = remaining == 0.0;
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Ends in"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .w(rems(7.0))
                            .rounded(theme().radius_md)
                            .px_2()
                            .py_1()
                            .text_center()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .role(Role::Timer)
                    .aria_label("Time left in the offer")
                    .child(clock_text),
            )
            .when(is_over, |parent| {
                parent.child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child("The offer ended"),
                )
            })
    }
}
