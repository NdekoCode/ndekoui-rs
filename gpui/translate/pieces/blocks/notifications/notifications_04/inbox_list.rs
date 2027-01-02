use ndekoui_gpui::page;

pub(super) fn move_row_focus_script(step: i64) {
    page::step_among("[data-inbox-row]", step);
}
