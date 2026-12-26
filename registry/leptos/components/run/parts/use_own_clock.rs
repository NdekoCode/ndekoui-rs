use leptos::prelude::*;
use ndekoui_leptos::effect::{start_interval, start_timeout};
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_document_visible;

pub fn use_is_own_clock_on(
    is_in_view: Signal<bool>,
    is_autoplaying: Signal<bool>,
    is_handled: Signal<bool>,
) -> Signal<bool> {
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    Signal::derive(move || {
        let is_in_view = is_in_view.get();
        let is_seen = is_in_view && is_visible.get();
        let has_taken_over = !is_autoplaying.get();
        let may_run = !should_reduce_motion.get() || is_handled.get();
        is_seen && has_taken_over && may_run
    })
}

pub fn use_interval(on_tick: impl Fn() + Clone + 'static, interval_ms: u64, is_on: Signal<bool>) {
    Effect::new(move |_| {
        if !is_on.get() {
            return;
        }
        let tick = on_tick.clone();
        let timer = start_interval(tick, interval_ms);
        on_cleanup(move || timer.clear());
    });
}

pub fn use_timeout(on_elapse: impl Fn() + Clone + 'static, delay_ms: u64, is_on: Signal<bool>) {
    Effect::new(move |_| {
        if !is_on.get() {
            return;
        }
        let elapse = on_elapse.clone();
        let timer = start_timeout(elapse, delay_ms);
        on_cleanup(move || timer.clear());
    });
}
