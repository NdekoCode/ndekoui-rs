use gpui::KeyDownEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;

pub fn is_escape_inside(event: &KeyDownEvent) -> bool {
    html::key_of(&event) == WebKey::Escape
}
