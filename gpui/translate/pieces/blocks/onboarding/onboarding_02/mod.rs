use ndekoui_gpui::page;

pub(super) fn focus_success_if_on_finish_script() {
    if page::has_focus_inside("[data-finish]") {
        page::focus_on("[data-success]");
    }
}
