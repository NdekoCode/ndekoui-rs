use std::sync::OnceLock;

use leptos::prelude::*;
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::time::now_ms;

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
pub fn MaintenanceClock() -> impl IntoView {
    let now = use_now(TICK_MS, true);
    let has_clock = Memo::new(move |_| now.get() > 0.0);
    let remaining = Memo::new(move |_| remaining_of(now.get()));
    let left = Memo::new(move |_| left_of(remaining.get()));
    let is_over = Memo::new(move |_| remaining.get() <= 0.0);
    let minutes = Signal::derive(move || left.get().minutes);
    let bar_style = move || {
        let share = bar_share_of(now.get());
        bar_style_of(share)
    };
    let started_text = move || started_text_of(now.get());
    let planned = planned_minutes();
    let planned_text = format!("Planned for {planned} minutes");
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-1.5">
                <p class="text-muted-foreground text-xs">"Back in about"</p>
                <Show when=move || is_over.get()>
                    <p class="text-[28px] leading-none font-semibold">"Any minute now"</p>
                </Show>
                <Show when=move || !is_over.get()>
                    <p class="text-[28px] leading-none font-semibold tabular-nums">
                        <span class="sr-only">{move || spoken_left_of(left.get())}</span>
                        <Show when=move || !has_clock.get()>
                            <span aria-hidden="true">{move || clock_text_of(left.get())}</span>
                        </Show>
                        <Show when=move || has_clock.get()>
                            <span aria-hidden="true" class="inline-flex items-baseline">
                                <MotionNumber value=minutes format=TWO_DIGITS />
                                <span>{move || seconds_text_of(left.get())}</span>
                            </span>
                        </Show>
                    </p>
                </Show>
            </div>
            <div class="flex flex-col gap-2">
                <div class="bg-foreground/10 h-1 overflow-hidden rounded-full">
                    <div
                        style=bar_style
                        class="bg-info h-full origin-left rounded-full transition-transform duration-1000 ease-linear"
                    ></div>
                </div>
                <p class="text-muted-foreground flex flex-wrap justify-between gap-x-3 text-xs tabular-nums">
                    <span>{started_text}</span>
                    <span>{planned_text}</span>
                </p>
            </div>
        </div>
    }
}
