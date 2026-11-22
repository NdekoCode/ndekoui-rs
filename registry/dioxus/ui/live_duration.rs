//! A duration that counts while its item runs, and the clock gate that holds
//! every clock below it still off screen.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};

const LIVE_DURATION: &str = "tabular-nums";

/// How often a running duration reads the time again, in milliseconds.
const TICK_MS: u64 = 100;

/// Holds every clock below it still while `is_active` is false, so nothing
/// draws again where nobody looks.
#[component]
pub fn ClockGate(is_active: ReadSignal<bool>, children: Element) -> Element {
    use_context_provider(|| ClockGateContext(is_active));
    children
}

/// `useLiveNow`: the page's time, read again every `interval_ms` while
/// `is_running`.
pub fn use_live_now(interval_ms: u64, is_running: bool) -> ReadSignal<f64> {
    use_now(interval_ms, is_running)
}

/// How long `item` has run: it counts every tenth of a second while
/// `is_running`, and holds once the item ended.
#[component]
pub fn LiveDuration(
    item: Timespan,
    is_running: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let now = use_live_now(TICK_MS, is_running);
    let time = now();
    let elapsed = elapsed_of(item, time);
    let text = format_duration(elapsed);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LIVE_DURATION, &caller_classes]);

    rsx! {
        span { class: classes, "{text}" }
    }
}
