#![allow(dead_code, reason = "a page uses only some of the parts")]

use ndekoui_gpui::page;

pub fn download_sheet(file_name: &str, text: &str) {
    page::download(file_name.to_string(), text.to_string());
}

pub fn print_sheet(text: &str) {
    print_script_script(&text.to_string());
}

pub(super) fn print_script_script(text: &str) {
    page::print(text);
}
