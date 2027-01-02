use ndekoui_gpui::page;

fn focus_field_from_keyboard_script(id: &str) {
    if page::is_focus_visible() {
        page::focus_id(id);
    }
}
