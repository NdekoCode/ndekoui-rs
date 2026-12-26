use dioxus::prelude::*;

pub fn is_escape_inside(event: &KeyboardEvent) -> bool {
    event.key() == Key::Escape
}
