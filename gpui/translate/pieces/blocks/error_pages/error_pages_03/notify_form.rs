use ndekoui_gpui::page;

pub(super) fn nudge_script(hint_id: &str) {
    page::shake(hint_id);
}
