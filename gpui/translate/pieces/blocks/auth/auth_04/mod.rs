use ndekoui_gpui::page;

pub(super) fn focus_later_script(selector: &str) {
    page::focus_on(selector);
}
