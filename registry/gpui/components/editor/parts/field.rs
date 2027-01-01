use ndekoui_gpui::page;

pub fn with_selection(id: &str, then: impl FnOnce(usize, usize) + 'static) {
    page::with_selection_id(id, then);
}

pub fn select_range(id: &str, start: usize, end: usize) {
    page::select_range_id(id, start, end);
}

pub fn scroll_to(id: &str) {
    page::reveal_id(id);
}
