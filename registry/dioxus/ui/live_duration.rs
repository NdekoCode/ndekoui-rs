use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};

const LIVE_DURATION: &str = "tabular-nums";

const TICK_MS: u64 = 100;

#[component]
pub fn ClockGate(is_active: ReadSignal<bool>, children: Element) -> Element {
    use_context_provider(|| ClockGateContext(is_active));
    children
}

pub fn use_live_now(interval_ms: u64, is_running: bool) -> ReadSignal<f64> {
    use_now(interval_ms, is_running)
}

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
