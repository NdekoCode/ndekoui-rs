use ndekoui_gpui::page;

pub(super) fn focus_guide_script() {
    page::focus_on("[data-step-cta],[data-step-row]");
}

pub(super) fn focus_guide_button_if_on_message_script() {
    if page::has_focus_inside("[data-complete]") {
        page::focus_on("[data-setup-guide]");
    }
}
