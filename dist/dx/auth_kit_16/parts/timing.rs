use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

pub fn use_after(
    is_running: impl Fn() -> bool + 'static,
    delay_ms: u64,
    finish: impl FnMut() + Copy + 'static,
) {
    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let timer = start_timeout(finish, delay_ms);
        on_cleanup(move || timer.clear());
    });
}
