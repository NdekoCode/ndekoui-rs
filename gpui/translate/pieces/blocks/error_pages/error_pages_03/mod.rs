use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn form_has_focus_script() -> Script {
    Script::run(|item| async move {
        let has_focus = page::has_focus_inside("[data-notify-field]");
        let _ = item.send(has_focus);
    })
}
