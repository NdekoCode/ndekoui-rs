use ndekoui_gpui::page;

fn scroll_frame_to_script(jump_key: &str, offset: f64, behavior: &str) {
    let glides = behavior == "smooth";
    page::start_on(&format!("[data-anchor=\"{jump_key}\"]"), offset, glides);
}

fn scroll_frame_top_script() {
    page::scroll_around_to("[data-anchor]", 0.0, false);
}
