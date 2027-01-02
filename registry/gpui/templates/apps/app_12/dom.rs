use ndekoui_gpui::page;

pub fn keep_focus(mut landings: Vec<String>) {
    landings.push("main".to_string());
    land_script(landings);
}

pub(super) fn land_script(landings: Vec<String>) {
    page::keep_focus(landings);
}
