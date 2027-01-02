use ndekoui_gpui::page;

pub(super) fn scroll_to_end_script(mark: &str) {
    page::scroll_to_end_on(&format!("ndekoui-chat={mark}"), false);
}
