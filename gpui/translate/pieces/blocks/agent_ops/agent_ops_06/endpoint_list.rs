use ndekoui_gpui::page;

pub(super) fn move_between_rows_script(step: isize) {
    page::step_among("[data-row]", step as i64);
}
