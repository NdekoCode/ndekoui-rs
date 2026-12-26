use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::use_prefers_reduced_motion;
use ndekoui_dioxus::visibility::use_document_visible;

pub fn use_is_own_clock_on(is_in_view: bool, is_autoplaying: bool, is_handled: bool) -> bool {
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_seen = is_in_view && is_visible();
    let has_taken_over = !is_autoplaying;
    let may_run = !should_reduce_motion() || is_handled;
    is_seen && has_taken_over && may_run
}

pub fn use_interval(on_tick: Callback<()>, interval_ms: u64, is_on: bool) {
    let follow = use_reactive((&is_on,), move |(is_on,)| {
        if !is_on {
            return;
        }
        let timer = start_interval(move || on_tick.call(()), interval_ms);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(follow);
}

pub fn use_timeout(on_elapse: Callback<()>, delay_ms: u64, is_on: bool) {
    let follow = use_reactive((&is_on,), move |(is_on,)| {
        if !is_on {
            return;
        }
        let timer = start_timeout(move || on_elapse.call(()), delay_ms);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(follow);
}
