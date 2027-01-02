use ndekoui_gpui::page;

pub(super) fn focus_rows_script(id: &str) {
    if !page::has_focus_inside(id) {
        page::focus_id(id);
    }
}
