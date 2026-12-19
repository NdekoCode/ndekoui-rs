//! The minutes and seconds clock of the prompt demos.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::media_clock::format_clock;

/// A minutes and seconds clock since `started_at`; only this text draws
/// again while it runs.
#[component]
pub fn ClockSince(
    started_at: f64,
    is_running: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let now = use_now(250, is_running);
    let elapsed = now() - started_at;
    let text = format_clock(elapsed);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["tabular-nums", &caller_classes]);
    rsx! {
        span { class: classes, "{text}" }
    }
}
