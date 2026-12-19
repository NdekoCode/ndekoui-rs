//! The minutes and seconds clock of the prompt demos.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::media_clock::format_clock;

/// A minutes and seconds clock since `started_at`; only this text draws
/// again while it runs.
#[component]
pub fn ClockSince(
    #[prop(into)] started_at: Signal<f64>,
    #[prop(into)] is_running: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let now = use_now(250, is_running);
    let text = move || {
        let elapsed = now.get() - started_at.get();
        format_clock(elapsed)
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["tabular-nums", &caller_classes])
    };
    view! { <span class=classes>{text}</span> }
}
