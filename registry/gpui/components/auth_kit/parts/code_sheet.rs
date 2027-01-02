use ndekoui_gpui::page;

pub fn download_sheet(file_name: &str, text: &str) {
    page::download(file_name.to_string(), text.to_string());
}

pub fn print_sheet(text: &str) {
    print_script_script(text);
}

pub(super) fn print_script_script(text: &str) {
    page::print(text);
}
