use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

fn focus_is_visible_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(page::is_focus_visible());
    })
}
