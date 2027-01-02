use ndekoui_gpui::page;

pub(super) fn caret_at_end_script() {
    page::caret_at_end_of_active();
}

pub(super) fn focus_actions_script() {
    page::focus_on("[data-slot=dropdown-menu-trigger]");
}
