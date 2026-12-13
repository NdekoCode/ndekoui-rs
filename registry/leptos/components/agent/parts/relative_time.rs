#![allow(dead_code, reason = "each item uses only some of the time words")]

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::live_duration::use_live_now;

const MINUTE_MS: f64 = 60_000.0;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const DAY_MS: f64 = 24.0 * HOUR_MS;

/// How long ago `at` was, seen from `now`, in a few words.
pub fn relative_time_of(at: f64, now: f64) -> String {
    let age = now - at;
    let elapsed = age.max(0.0);
    if elapsed < MINUTE_MS {
        return "just now".to_string();
    }
    if elapsed < HOUR_MS {
        let minutes = (elapsed / MINUTE_MS).floor();
        return format!("{minutes} min ago");
    }
    if elapsed < DAY_MS {
        let hours = (elapsed / HOUR_MS).floor();
        return format!("{hours} h ago");
    }
    let days = (elapsed / DAY_MS).floor();
    if days == 1.0 {
        return "yesterday".to_string();
    }
    format!("{days} days ago")
}

/// How long ago a moment was, counted again each second.
#[component]
pub fn RelativeTime(
    #[prop(into)] at: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let now = use_live_now(1000, true);
    let label = move || relative_time_of(at.get(), now.get());
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["tabular-nums", &caller_classes])
    };
    view! { <span class=classes>{label}</span> }
}
