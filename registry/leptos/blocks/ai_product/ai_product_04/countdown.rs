use std::sync::OnceLock;

use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_agent_run::use_now;

use super::data::OFFER_LENGTH_MS;

const SECOND_MS: f64 = 1000.0;

const MINUTE_MS: f64 = 60.0 * SECOND_MS;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const DAY_MS: f64 = 24.0 * HOUR_MS;

const TICK_MS: u64 = 1000;

/// When the page loaded: the first time the clock asks.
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

/// The time left: the length of the offer until the browser has a clock,
/// so the page and its first paint agree.
fn remaining_of(now: f64) -> f64 {
    let has_clock = now > 0.0;
    if !has_clock {
        return OFFER_LENGTH_MS;
    }
    let left = ends_at() - now;
    left.max(0.0)
}

/// The only part of the block that ticks. Until the browser has a clock the
/// length of the offer stands in, so the page and its first paint agree.
#[component]
pub fn Countdown() -> impl IntoView {
    let now = use_now(TICK_MS, true);
    let remaining = Memo::new(move |_| remaining_of(now.get()));
    let clock_text = move || clock_text_of(remaining.get());
    let is_over = move || remaining.get() == 0.0;
    view! {
        <p class="flex items-center gap-2 text-[13px]">
            <span class="text-muted-foreground">"Ends in"</span>
            <span
                role="timer"
                aria-label="Time left in the offer"
                class="bg-foreground/[0.06] inline-block w-28 rounded-md px-2 py-1 text-center font-medium tabular-nums"
            >
                {clock_text}
            </span>
            <Show when=is_over>
                <span class="text-muted-foreground">"The offer ended"</span>
            </Show>
        </p>
    }
}
