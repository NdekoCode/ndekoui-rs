use ndekoui_gpui::page;

fn reveal_script(selector: &str, _: &str) {
    page::reveal_on(selector);
}
