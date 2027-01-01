use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn follow_shortcut_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_wanted = pressed.has_command() && pressed.is_letter("k");
            if is_wanted {
                let _ = item.send("palette".to_string());
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
