use dioxus::prelude::*;

/// True for Escape pressed inside the element that listens. A list opened from a field is drawn
/// outside its panel and closes on its own Escape, which goes no further, so the key alone says
/// it.
pub fn is_escape_inside(event: &KeyboardEvent) -> bool {
    event.key() == Key::Escape
}
