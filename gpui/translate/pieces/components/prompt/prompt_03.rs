use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;

const WIDE_FROM_PX: f64 = 640.0;

fn watch_width_script() -> Script {
    Script::run(|item| async move {
        let mut last = None;
        while !item.has_heard() {
            let is_wide = page::window_width() >= WIDE_FROM_PX;
            if last != Some(is_wide) {
                last = Some(is_wide);
                let _ = item.send(is_wide);
            }
            wait_ms(150).await;
        }
    })
}
