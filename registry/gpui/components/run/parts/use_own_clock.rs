use ndekoui_gpui::effect::{
    on_cleanup, start_interval, start_timeout, use_reactive_cleanup_effect,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

#[track_caller]
pub fn use_is_own_clock_on(
    window: &mut Window,
    cx: &mut App,
    is_in_view: bool,
    is_autoplaying: bool,
    is_handled: bool,
) -> bool {
    let is_visible = use_document_visible(window, cx);
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let is_seen = is_in_view && is_visible();
    let has_taken_over = !is_autoplaying;
    let may_run = !should_reduce_motion() || is_handled;
    is_seen && has_taken_over && may_run
}

#[track_caller]
pub fn use_interval(
    window: &mut Window,
    cx: &mut App,
    on_tick: Callback<()>,
    interval_ms: u64,
    is_on: bool,
) {
    use_reactive_cleanup_effect(window, cx, (is_on,), move |(is_on,)| {
        if !is_on {
            return;
        }
        let timer = start_interval(
            {
                let on_tick = on_tick.clone();
                move || on_tick.call(())
            },
            interval_ms,
        );
        on_cleanup(move || timer.clear());
    });
}

#[track_caller]
pub fn use_timeout(
    window: &mut Window,
    cx: &mut App,
    on_elapse: Callback<()>,
    delay_ms: u64,
    is_on: bool,
) {
    use_reactive_cleanup_effect(window, cx, (is_on,), move |(is_on,)| {
        if !is_on {
            return;
        }
        let timer = start_timeout(
            {
                let on_elapse = on_elapse.clone();
                move || on_elapse.call(())
            },
            delay_ms,
        );
        on_cleanup(move || timer.clear());
    });
}
