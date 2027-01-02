use ndekoui_gpui::page;

pub(super) fn scroll_to_end_script(mark: &str, is_first: bool, behavior: &str) {
    let glides = !is_first && behavior == "smooth";
    page::scroll_to_end_on(&format!("ndekoui-conversation={mark}"), glides);
}
