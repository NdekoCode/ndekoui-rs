//! `app/docs/sliding-number/clock.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::time::{local_offset_ms, now_ms};

use crate::components::core::sliding_number::SlidingNumber;

const SECOND_MS: u64 = 1000;

const SECONDS_PER_HOUR: f64 = 3600.0;

const SECONDS_PER_DAY: f64 = 86_400.0;

/// The whole seconds since midnight, on the local clock.
fn second_of_day() -> f64 {
    let now = now_ms();
    let local = now + local_offset_ms(now);
    let seconds = (local / 1000.0).floor();
    seconds.rem_euclid(SECONDS_PER_DAY)
}

fn hours_of(second: f64) -> f64 {
    let hours = second / SECONDS_PER_HOUR;
    hours.floor()
}

fn minutes_of(second: f64) -> f64 {
    let into_hour = second % SECONDS_PER_HOUR;
    let minutes = into_hour / 60.0;
    minutes.floor()
}

#[component]
pub fn Clock() -> Element {
    let mut second = use_signal(second_of_day);
    use_cleanup_effect(move || {
        let timer = start_interval(move || second.set(second_of_day()), SECOND_MS);
        on_cleanup(move || timer.clear());
    });
    let hours = hours_of(second());
    let minutes = minutes_of(second());
    let seconds = second() % 60.0;

    rsx! {
        div { class: "text-foreground flex items-center gap-0.5 tabular-nums",
            SlidingNumber { value: hours, pad_start: true }
            span { class: "text-muted-foreground", ":" }
            SlidingNumber { value: minutes, pad_start: true }
            span { class: "text-muted-foreground", ":" }
            SlidingNumber { value: seconds, pad_start: true }
        }
    }
}
