use ndekoui_gpui::page;

pub(super) fn focus_next_step_script() {
    if page::has_focus_inside("[data-send]") {
        page::focus_on("[data-next],[data-reopen]");
    }
}

pub(super) fn focus_heading_if_row_hidden_script(id: &str) {
    let is_shown = page::place_of(&format!("[data-row={id}]")).is_some();
    if !is_shown {
        page::focus_on("[data-pane-heading]");
    }
}
