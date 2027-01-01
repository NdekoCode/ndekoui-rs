use ndekoui_gpui::page;

const SECTION_GAP_PX: f64 = 20.0;

fn open_section_script(_: &str, section_id: &str) {
    page::start_on(section_id, SECTION_GAP_PX, false);
}
