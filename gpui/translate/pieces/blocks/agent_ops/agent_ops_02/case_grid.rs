use ndekoui_gpui::page;

pub(super) fn move_between_rows_script(step: i64) {
    page::step_among("[data-case]", step);
}
