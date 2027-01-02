use ndekoui_gpui::effect::{Timer, on_cleanup, start_timeout, use_reactive_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

/// Calls `on_end` once the slide was shown for `duration_ms`. The time holds while `is_running` is
/// false, and starts again with each slide and each time the rotation is turned on.
#[track_caller]
pub fn use_slide_clock(
    window: &mut Window,
    cx: &mut App,
    slide_key: &'static str,
    is_rotating: bool,
    is_running: bool,
    duration_ms: f64,
    on_end: Callback<()>,
) {
    let left_ms = use_hook(window, cx, || CopyValue::new(duration_ms));
    use_reactive_effect(window, cx, (slide_key, is_rotating), move |_| {
        left_ms.set(duration_ms);
    });
    let turn = (slide_key, is_rotating, is_running);
    use_reactive_cleanup_effect(window, cx, turn, move |(_, _, is_running)| {
        if !is_running {
            return;
        }
        let started_at = now_ms();
        let on_end = on_end.clone();
        let waiting: Timer = start_timeout(move || on_end.call(()), left_ms.get() as u64);
        on_cleanup(move || {
            waiting.clear();
            let elapsed = now_ms() - started_at;
            left_ms.with_mut(|left| *left = (*left - elapsed).max(0.0));
        });
    });
}
