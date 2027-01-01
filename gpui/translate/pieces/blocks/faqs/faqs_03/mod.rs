use ndekoui_gpui::page;

fn scroll_row_into_view_script(anchor: &str, _: &str) {
    page::reveal_id(anchor);
}
