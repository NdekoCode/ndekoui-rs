use ndekoui_gpui::page;

pub(super) fn return_to_field_script(field_id: &str) {
    if page::is_focus_visible() {
        page::focus_id(field_id);
    }
}
