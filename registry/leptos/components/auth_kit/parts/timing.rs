use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

pub fn use_after(
    is_running: impl Fn() -> bool + 'static,
    delay_ms: u64,
    finish: impl Fn() + Copy + 'static,
) {
    Effect::new(move |_| {
        if !is_running() {
            return;
        }
        let timer = start_timeout(finish, delay_ms);
        on_cleanup(move || timer.clear());
    });
}
