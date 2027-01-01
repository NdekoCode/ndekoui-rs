use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

fn watch_caps_lock_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let _ = item.send(pressed.is_caps_on);
            false
        });
        let _ = item.recv::<()>().await;
    })
}
