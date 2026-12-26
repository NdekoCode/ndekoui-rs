use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};

const LIVE_DURATION: &str = "tabular-nums";

const TICK_MS: u64 = 100;

#[component]
pub fn ClockGate(#[prop(into)] is_active: Signal<bool>, children: Children) -> impl IntoView {
    let gate = ClockGateContext(is_active);
    view! { <Provider value=gate>{children()}</Provider> }
}

pub fn use_live_now(interval_ms: u64, is_running: impl Into<Signal<bool>>) -> Signal<f64> {
    use_now(interval_ms, is_running)
}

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
