use std::sync::OnceLock;

use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::time::now_ms;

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

/// When the page loaded: the first time the clock asks.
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

/// Until the browser has a clock, the planned figure stands in.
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

fn bar_style_of(share: f64) -> String {
    format!("transform:scaleX({share})")
}

/// The only part of the page that ticks. Until the browser has a clock, the planned figure stands
/// in, so the page and its first paint agree; the clock takes over at the same value. The seconds
/// tick without stopping, so they are plain figures; the minutes change once a minute and roll.
#[component]
pub fn MaintenanceClock() -> Element {
    let now = use_now(TICK_MS, true);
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
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex flex-col gap-1.5",
                p { class: "text-muted-foreground text-xs", "Back in about" }
                if is_over {
                    p { class: "text-[28px] leading-none font-semibold", "Any minute now" }
                }
                if !is_over {
                    p { class: "text-[28px] leading-none font-semibold tabular-nums",
                        span { class: "sr-only", "{spoken}" }
                        if !has_clock {
                            span { aria_hidden: "true", "{clock_text}" }
                        }
                        if has_clock {
                            span {
                                aria_hidden: "true",
                                class: "inline-flex items-baseline",
                                MotionNumber { value: left.minutes, format: TWO_DIGITS }
                                span { "{seconds_text}" }
                            }
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                div { class: "bg-foreground/10 h-1 overflow-hidden rounded-full",
                    div {
                        style: bar_style,
                        class: "bg-info h-full origin-left rounded-full transition-transform duration-1000 ease-linear",
                    }
                }
                p { class: "text-muted-foreground flex flex-wrap justify-between gap-x-3 text-xs tabular-nums",
                    span { "{started_text}" }
                    span { "Planned for {planned} minutes" }
                }
            }
        }
    }
}
