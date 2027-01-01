use ndekoui_gpui::page;

const NEEDS_YOU_GAP_PX: f64 = 16.0;

fn review_script(behavior: &str) {
    let glides = behavior == "smooth";
    page::start_on(NEEDS_YOU, NEEDS_YOU_GAP_PX, glides);
    page::focus_on(NEEDS_YOU);
}
