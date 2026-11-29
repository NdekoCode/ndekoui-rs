//! A duration that counts while its item runs, and the clock gate that holds
//! every clock below it still off screen.

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};

const LIVE_DURATION: &str = "tabular-nums";

/// How often a running duration reads the time again, in milliseconds.
const TICK_MS: u64 = 100;

/// Holds every clock below it still while `is_active` is false, so nothing
/// draws again where nobody looks.
#[component]
pub fn ClockGate(#[prop(into)] is_active: Signal<bool>, children: Children) -> impl IntoView {
    let gate = ClockGateContext(is_active);
    view! { <Provider value=gate>{children()}</Provider> }
}

/// `useLiveNow`: the page's time, read again every `interval_ms` while
/// `is_running`.
pub fn use_live_now(interval_ms: u64, is_running: impl Into<Signal<bool>>) -> Signal<f64> {
    use_now(interval_ms, is_running)
}

/// How long `item` has run: it counts every tenth of a second while
/// `is_running`, and holds once the item ended.
#[component]
pub fn LiveDuration(
    #[prop(into)] item: Signal<Timespan>,
    #[prop(into)] is_running: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let now = use_live_now(TICK_MS, is_running);
    let text = move || {
        let timespan = item.get();
        let time = now.get();
        let elapsed = elapsed_of(timespan, time);
        format_duration(elapsed)
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LIVE_DURATION, &caller_classes])
    };

    view! { <span class=classes>{text}</span> }
}
