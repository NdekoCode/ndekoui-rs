use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

#[track_caller]
pub fn use_after(
    window: &mut Window,
    cx: &mut App,
    is_running: impl Fn() -> bool + 'static,
    delay_ms: u64,
    finish: impl FnMut() + Clone + 'static,
) {
    use_cleanup_effect(window, cx, move || {
        if !is_running() {
            return;
        }
        let timer = start_timeout(finish.clone(), delay_ms);
        on_cleanup(move || timer.clear());
    });
}
