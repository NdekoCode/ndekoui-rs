use ndekoui_gpui::page;

pub const CANVAS_FRAME: &str = "[data-canvas-frame]";

pub const INSPECTOR_HEADING: &str = "[data-inspector-heading]";

pub fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub fn focus_node(id: &str) {
    let selector = format!("[data-node=\"{id}\"]");
    focus_later(&selector);
}
