use ndekoui_gpui::page;

pub fn focus_later(selector: String) {
    page::focus_on(&selector);
}
