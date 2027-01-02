use ndekoui_gpui::page;

pub(super) fn focus_field_script(_message_id: &str, selector: &str) {
    page::focus_on(selector);
}
