use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::{local_offset_ms, now_ms};

const DAY_SECONDS: i64 = 86_400;

fn read_seconds_until_midnight_script() -> Script {
    Script::run(|item| async move {
        let now = now_ms();
        let here_ms = now + local_offset_ms(now);
        let seconds = (here_ms / 1000.0).floor() as i64;
        let since_midnight = seconds.rem_euclid(DAY_SECONDS);
        let _ = item.send(DAY_SECONDS - since_midnight);
    })
}
