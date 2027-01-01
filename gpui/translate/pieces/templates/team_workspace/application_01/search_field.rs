use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn follow_slash_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_slash = pressed.is_bare() && pressed.is_letter("/");
            let is_wanted = is_slash && !pressed.is_typing;
            if is_wanted {
                let _ = item.send(true);
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
