use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn follow_shortcuts_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_palette = pressed.has_command() && pressed.is_letter("k");
            if is_palette {
                let _ = item.send("palette".to_string());
                return true;
            }
            let is_create = pressed.is_bare() && pressed.is_letter("c");
            let is_wanted = is_create && !pressed.is_typing;
            if is_wanted {
                let _ = item.send("create".to_string());
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
