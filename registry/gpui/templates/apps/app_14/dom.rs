use ndekoui_gpui::page;

pub fn keep_focus(mut landings: Vec<String>) {
    landings.push("main".to_string());
    land_script(landings);
}

pub fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

pub(super) fn land_script(landings: Vec<String>) {
    page::keep_focus(landings);
}
