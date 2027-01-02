use ndekoui_gpui::page;

pub fn focus_on(id: &str) {
    page::reveal_id(id);
}
