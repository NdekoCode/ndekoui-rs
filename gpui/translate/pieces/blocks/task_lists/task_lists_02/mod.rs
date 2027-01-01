use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn follow_escape_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_escape = pressed.key == WebKey::Escape;
            let is_wanted = is_escape && !pressed.is_typing && !pressed.is_in_menu;
            if is_wanted {
                let _ = item.send(true);
            }
            // What is open closes with the same key.
            false
        });
        let _ = item.recv::<bool>().await;
    })
}
