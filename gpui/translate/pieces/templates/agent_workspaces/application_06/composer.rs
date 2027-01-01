use ndekoui_gpui::page;

fn nudge_script(selector: &str) {
    page::shake(selector);
}

fn picker_script(mark: &str, action: &str) {
    let opens = action == "open";
    if opens {
        page::click_on(&format!("[data-ndekoui-file-input=\"{mark}\"]"));
    }
}
